use crate::{cmd_manager, db::Db,model::*,ai,oauth,platforms,vault,modules};
use serde_json::{json,Value};
use std::{collections::{HashMap,HashSet},path::PathBuf,sync::{Arc,Mutex},time::{Instant,Duration}};
use tokio::sync::{broadcast,mpsc,Semaphore};
use tauri::Emitter;
/// Nome do evento para o aplicativo: o Tauri só aceita `[a-zA-Z0-9-_/:]` e
 /// rejeita pontos (que são o padrão do WebSocket). `audio.play` vira
 /// `audio-play` só na ponte — o broadcast continua com o nome de sempre.
 pub fn app_event_name(kind: &str) -> String {
  kind.replace('.', "-")
 }
pub struct Runtime {
 pub db:Arc<Db>,pub base:PathBuf,pub http:reqwest::Client,
 pub tx:mpsc::Sender<Event>,pub broadcast:broadcast::Sender<Value>,
 pub app:Mutex<Option<tauri::AppHandle>>,
 pub connections:Mutex<HashMap<String,tokio::task::JoinHandle<()>>>,
 pub statuses:Mutex<HashMap<String,String>>,
 pub discord_tasks:Mutex<HashMap<String,tokio::task::JoinHandle<()>>>,
 pub discord_status:Mutex<HashMap<String,String>>,
 pub discord_cache:Mutex<HashMap<String,crate::discord::Cache>>,
 pub timer_pending:Mutex<std::collections::HashSet<String>>,
 pub cooldowns:Mutex<HashMap<String,Instant>>,
 pub conversation:Mutex<crate::conversation::History>,
 pub live:crate::live_state::LiveStates,
 pub dashboard:crate::dashboard::Dashboard,
 pub heart_rate:crate::heart_rate::Sensors,
 pub spotify:crate::spotify::States,
 pub listen:crate::listen::Sessions,
 pub chat_extras:Mutex<crate::chat_extras::State>,
 /// O que o aplicativo acabou de falar no chat (eco instantâneo): o retorno do
 /// EventSub da conta do bot consome aqui para não aparecer duas vezes.
 pub bot_sent:Mutex<std::collections::VecDeque<(String,String,Instant)>>,
 pub runs:crate::runs::Runs,
 pub obs:crate::obs::Locks,
 pub voice_fx:crate::voice_fx::Fx,
 pub voicemod:crate::voicemod::Voice,
 pub voice_resgates:crate::voice_redemptions::Engine,
 pub intents:crate::intents::Intents,
 pub audio:crate::audio::Sinks,
 pub seen:Mutex<HashMap<String,Instant>>,
 pub seen_chatters:Mutex<HashMap<String,(String,Instant)>>,
 pub chat_seen:Mutex<HashMap<String,HashSet<String>>>,
 pub emote_counts:Mutex<HashMap<String,HashMap<String,u64>>>,
 pub module_lock:Mutex<()>,pub vault_lock:Mutex<()>,pub send_locks:Mutex<HashMap<String,Arc<tokio::sync::Mutex<Instant>>>>,
 pub api_token:String,pub api_port:Mutex<u16>,pub actor:Mutex<String>,
}
impl Runtime {
 pub fn new(base:PathBuf)->Result<Arc<Self>,String>{
 std::fs::create_dir_all(&base).map_err(|e|e.to_string())?;
 crate::secrets::init(&base);
 let db=Arc::new(Db::open(&base.join("botlive.sqlite"))?);
 let runs=crate::runs::Runs::open(db.clone())?;
 let (tx,rx)=mpsc::channel(512);let (broadcast,_)=broadcast::channel(512);
 let http=reqwest::Client::builder().timeout(Duration::from_secs(30)).redirect(reqwest::redirect::Policy::none()).build().map_err(|e|e.to_string())?;
 let actor=if db.get("accessEnabled")==true{"locked"}else{"owner"}.to_owned();
 let rt=Arc::new(Self{actor:Mutex::new(actor),db,base,http,tx,broadcast,app:Mutex::new(None),connections:Mutex::new(HashMap::new()),statuses:Mutex::new(HashMap::new()),discord_tasks:Mutex::new(HashMap::new()),discord_status:Mutex::new(HashMap::new()),discord_cache:Mutex::new(HashMap::new()),timer_pending:Mutex::new(std::collections::HashSet::new()),cooldowns:Mutex::new(HashMap::new()),conversation:Mutex::new(crate::conversation::History::default()),live:crate::live_state::LiveStates::default(),dashboard:crate::dashboard::Dashboard::default(),heart_rate:crate::heart_rate::Sensors::default(),spotify:crate::spotify::States::default(),listen:crate::listen::Sessions::default(),chat_extras:Mutex::new(crate::chat_extras::State::default()),bot_sent:Mutex::new(std::collections::VecDeque::new()),runs,obs:crate::obs::Locks::default(),voice_fx:crate::voice_fx::Fx::default(),voicemod:crate::voicemod::Voice::default(),voice_resgates:crate::voice_redemptions::Engine::default(),intents:crate::intents::Intents::default(),audio:crate::audio::Sinks::default(),seen:Mutex::new(HashMap::new()),seen_chatters:Mutex::new(HashMap::new()),chat_seen:Mutex::new(HashMap::new()),emote_counts:Mutex::new(HashMap::new()),module_lock:Mutex::new(()),vault_lock:Mutex::new(()),send_locks:Mutex::new(HashMap::new()),api_token:format!("{}{}",uuid::Uuid::new_v4().simple(),uuid::Uuid::new_v4().simple()),api_port:Mutex::new(0)});
 crate::voice_redemptions::restore_saved(&rt);
 tokio::spawn(worker(rt.clone(),rx));Ok(rt)
 }
 pub fn emit(&self,kind:&str,payload:Value){
 let _=self.broadcast.send(json!({"type":kind,"payload":payload}));
 let actor=crate::access::current(self);
 let visible=actor=="owner"||(actor!="locked"&&payload["profileId"].as_str().is_some_and(|id|self.db.profile(id).is_ok_and(|p|p.editors.contains(&actor))));
 if visible{if let Some(app)=self.app.lock().unwrap().as_ref(){
  if let Err(err)=app.emit(app_event_name(kind).as_str(),payload){
   // Nunca mais em silêncio: um evento que não chega é um sintoma visível.
   eprintln!("[BotLive] evento {kind} não chegou ao aplicativo: {err}");
  }
 }}
 }
 pub fn log(&self,p:&str,kind:&str,msg:&str,status:&str){let log=self.db.log(p,kind,msg,status);self.emit("activity",serde_json::to_value(log).unwrap());}
 pub fn status(&self,p:&str,status:&str){self.statuses.lock().unwrap().insert(p.into(),status.into());self.emit("connection",json!({"profileId":p,"status":status}));}
 pub async fn submit(&self,e:Event)->Result<(),String>{
 if e.kind=="timer"&&!e.simulated{return Err("Timers reais são executados apenas pelo agendador interno".into())}
 self.db.profile(&e.profile_id)?;
 if e.message.len()>16000||e.id.len()>200{return Err("Evento muito grande".into())}
 {
 let mut seen=self.seen.lock().unwrap();seen.retain(|_,t|t.elapsed()<Duration::from_secs(600));
 if seen.len()>5000{seen.clear();}
 let key=format!("{}:{}",e.profile_id,e.id);if seen.contains_key(&key){return Ok(())}
 self.tx.try_send(e).map_err(|_|"Fila cheia. Aguarde e tente novamente.".to_string())?;
 seen.insert(key,Instant::now());
 }
 Ok(())
 }
 pub async fn connect(self:&Arc<Self>,id:&str)->Result<(),String>{
 let mut p=self.db.profile(id)?;
 self.disconnect(id);
 if p.platform=="kick"{return Err("A recepção de eventos Kick exige um webhook público. Configure uma ponte que encaminhe eventos para a API local; o envio de mensagens já está disponível após OAuth.".into())}
 let bot_token=oauth::token(&self.http,&p,"bot").await?;
 if p.platform=="twitch"&&(p.third_party||p.channel_id.is_empty()){
  let resolved=platforms::resolve_channel(&self.http,&p,&bot_token).await?;
  if resolved!=p.channel_id{p.channel_id=resolved;self.db.save_profile(&p)?;}
 }
 crate::labels::session_reset(&self.db,&p);
 self.status(id,"connecting");
 let rt=self.clone();let key=id.to_string();
 let task=tokio::spawn(async move{
 let mut delay=2;
 loop {
 let result=if p.platform=="twitch"{platforms::twitch(rt.clone(),p.clone()).await}else{platforms::youtube(rt.clone(),p.clone()).await};
 if let Err(e)=result {rt.log(&p.id,"connection",&e,"error");}
 rt.status(&p.id,"reconnecting");
 tokio::time::sleep(Duration::from_secs(delay)).await;delay=(delay*2).min(60);
 }
 });
 self.connections.lock().unwrap().insert(key,task);Ok(())
 }
 pub fn disconnect(&self,id:&str){if let Some(h)=self.connections.lock().unwrap().remove(id){h.abort();}self.intents.replies.clear(id);self.status(id,"offline");self.dashboard.subscriptions.lock().unwrap().remove(id);}
 pub async fn send(&self,p:&Profile,e:&Event,text:&str)->Result<(),String>{self.send_with(p,e,text,None).await}
 pub async fn send_with(&self,p:&Profile,e:&Event,text:&str,f:Option<&Flow>)->Result<(),String>{
  // O mesmo endereço sai uma vez só: a IA imita as respostas anteriores do bot
  // (elas ficam na memória da conversa) e repetia o link junto do enfeite.
  let clean=crate::links::dedupe(text);let text=clean.as_str();
 let current=self.db.profile(&p.id)?;let p=&current;
 let (kind,color)=f.map(|f|(f.send_type.as_str(),f.send_color.as_str())).unwrap_or(("chat","primary"));
 let label=if kind=="announce"{"Anúncio"}else if kind=="pin"{"Mensagem fixada"}else if kind=="shoutout"{"Destaque"}else{"Mensagem"};
 if text.trim().is_empty(){return Ok(())}
 if blocked(text,p){return Err("Mensagem bloqueada pelas restrições do perfil".into())}
 if e.simulated {let tag=if kind=="chat" {String::new()}else{format!(" [{label}]")};self.log(&p.id,"chat",&format!("[Simulação]{tag} {text}"),"success");return Ok(())}
 let limiter={self.send_locks.lock().unwrap().entry(p.id.clone()).or_insert_with(||Arc::new(tokio::sync::Mutex::new(Instant::now()-Duration::from_secs(60)))).clone()};
 let mut last=limiter.lock().await;
 let interval=Duration::from_millis(1600);
 if last.elapsed()<interval{tokio::time::sleep(interval-last.elapsed()).await;}
 let fresh=self.db.profile(&p.id)?;
 if e.data["directedReply"]==true{self.intents.replies.validate(&fresh,e)?;}
 if e.kind=="timer"&&e.data["timerId"].is_string()&&!e.simulated&&!crate::timers::event_active(self,e){return Err("Timer pausado ou perfil desconectado".into())}
 if blocked(text,&fresh){return Err("Mensagem bloqueada pelas restrições atuais do perfil".into())}
 // A reply always goes back to the channel the question came from.
 let note=if kind=="chat" {None}else{Some("Anúncio, fixação e destaque valem só para o chat da Twitch: publicado como mensagem comum.")};
 // Responder à pessoa: a Twitch prende a mensagem no fio de quem falou e o Discord
 // cita a original. Quem não tem essa API avisa no Histórico e envia a mensagem comum.
 let want_reply=f.map(|f|f.reply_to).unwrap_or(false)&&kind=="chat";
 let mut reply=String::new();let mut reply_note:Option<String>=None;
 if want_reply {
  if crate::discord::from_discord(e).is_some(){reply=e.data["discord"]["id"].as_str().unwrap_or("").to_owned();}
  else if fresh.platform=="twitch"{reply=e.data["message_id"].as_str().unwrap_or("").to_owned();}
  else {let who=if fresh.platform=="kick"{"O Kick"}else if fresh.platform=="youtube"{"O YouTube"}else{"Esta plataforma"};reply_note=Some(format!("{who} não tem resposta direcionada: a mensagem saiu sem o fio de quem falou."));}
 }
 if let Some(channel)=crate::discord::from_discord(e){
  if crate::discord::config(self,&fresh.id)["enabled"]!=true{return Err("O bot do Discord está desativado".into())}
  if channel.is_empty(){return Err("O Discord não informou o canal de origem".into())}
  if reply.is_empty(){crate::discord::post(self,&fresh,&channel,text).await?;}else{crate::discord::post_reply(self,&fresh,&channel,text,Some(&reply)).await?;}
  if let Some(note)=note{self.log(&p.id,"discord",note,"info");}
 }else{
  platforms::send_as(self,&fresh,text,kind,color,if reply.is_empty(){None}else{Some(reply.as_str())}).await?;
  // A resposta do bot aparece no chat do overlay junto com as mensagens dos
  // espectadores, sem exigir nada de quem só assiste.
  if kind=="chat"{crate::chat_overlay::bot(self,&fresh,text);}
  if kind!="chat"&&fresh.platform!="twitch"{if let Some(note)=note{self.log(&p.id,"chat",note,"info");}}
 }
 if let Some(note)=reply_note{self.log(&p.id,"chat",&note,"info");}
 *last=Instant::now();
 self.conversation.lock().unwrap().sent(&p.id,text);
 self.log(&p.id,"chat",text,"success");Ok(())
 }
}
async fn worker(rt:Arc<Runtime>,mut rx:mpsc::Receiver<Event>){
 let permits=Arc::new(Semaphore::new(16));
 while let Some(event)=rx.recv().await{
 let Ok(permit)=permits.clone().acquire_owned().await else {break};
 let rt=rt.clone();
 tokio::spawn(async move{let _permit=permit;process(rt,event).await;});
 }
}
pub async fn process(rt:Arc<Runtime>,e:Event){
 if e.kind=="heartRate"&&!e.simulated&&!crate::heart_rate::trusted(&rt,&e){return}
 let _pending=crate::timers::Pending(rt.clone(),if e.kind=="timer"&&!e.simulated{e.data["timerId"].as_str().map(str::to_owned)}else{None});
 let Ok(p)=rt.db.profile(&e.profile_id) else{return};
 rt.intents.replies.observe(&p,&e);
 if e.kind=="heartRate"&&p.modules["heartRate"]!=true{return}
 // Deleções da Twitch (apagar mensagem, limpar chat) só mexem no overlay do
 // chat: removem o que já estava renderizado e seguem o fluxo do bot.
 if matches!(e.kind.as_str(),"chat.delete"|"chat.deleteUser"|"chat.clear"){if !e.simulated{crate::chat_overlay::removed(&rt,&p,&e);}return}
 // Mensagem da conta do bot: o dono quer ver no overlay o que o bot fala, mas
 // ela não dispara automações, pontos nem presença.
 if e.kind=="chat"&&!e.simulated&&!p.bot_id.is_empty()&&e.user_id==p.bot_id{
  crate::chat_overlay::fire(&rt,&p,&e);
  return;
 }
 crate::dashboard::record(&rt,&p,&e);
 // Mensagem de teste não registra frequência nem infla a explosão de emotes: o
 // ensaio não pode mexer em estado que a live usa para decidir.
 if e.kind=="chat"&&!e.simulated{crate::twitch_ops::note_chatter(&rt,&e);crate::emote_burst::count(&rt,&p.id,&e);}
 // A mensagem entra no chat do overlay antes dos comandos: o que o espectador
 // digitou aparece na fonte do OBS mesmo quando o bot responde ou modera.
 if e.kind=="chat"&&!e.simulated{crate::chat_overlay::fire(&rt,&p,&e);}
  // Novo: Tratar !cmd apenas para moderadores e streamer
  if e.kind=="chat"&&!e.simulated&&!p.bot_id.is_empty()&&e.user_id!=p.bot_id&&e.message.starts_with("!cmd") {
    // Verificar se o usuário tem permissão de moderador ou broadcaster
    if crate::model::permitted("moderator", &e.role) {
      let op_result = cmd_manager::parse(&e.message);
      match op_result {
        Ok(op) => {
          let exec_result = cmd_manager::execute(&rt.db, &e.profile_id, op);
          match exec_result {
            Ok(msg) => {
                // Envia a resposta para o chat
                let _ = rt.send(&p, &e, &msg).await;
            }
            Err(err) => {
                let _ = rt.send(&p, &e, &err).await;
            }
          }
        }
        Err(parse_err) => {
            let _ = rt.send(&p, &e, &format!("Erro ao processar comando: {}", parse_err)).await;
        }
      }
      return;
    }
  }
 // Nativos !setgame e !settitle: moderadores e streamer digitam no chat e o
 // bot executa pela própria conta, sem precisar de automação. Quem criar uma
 // automação própria com o mesmo comando usa o fluxo em vez do nativo.
 if e.kind=="chat"&&!e.simulated&&!p.bot_id.is_empty()&&e.user_id!=p.bot_id{
  if let Some((op,rest))=crate::twitch_ops::builtin_command(&e.message){
   if crate::model::permitted("moderator",&e.role){
    let first=e.message.split_whitespace().next().unwrap_or("");
    let custom=rt.db.flows(&e.profile_id).unwrap_or_default().iter().any(|f|f.enabled&&f.trigger.kind=="command"&&crate::model::command_any(&f.trigger.pattern,first));
    if !custom{
     if rest.trim().is_empty(){let _=rt.send(&p,&e,if op=="game"{"Use: !setgame Nome do Jogo"}else{"Use: !settitle Novo título"}).await;}
     else{
      let a=crate::model::Action{kind:"twitch".into(),text:String::new(),target:String::new(),value:0,condition:String::new(),punish:String::new(),tw_op:op.into(),..Default::default()};
      let trigger=if op=="game"{"!setgame"}else{"!settitle"};
      match crate::twitch_ops::run(&rt,&p,&e,&a,rest,trigger,None).await{
       Ok(msg)=>{let _=rt.send(&p,&e,&msg).await;},
       Err(err)=>{let _=rt.send(&p,&e,&err).await;}
      }
     }
     return;
    }
   }
  }
 }
 // Comandos naturais no chat: streamer e moderadores escrevem por extenso e o
 // bot faz o mesmo que !setgame/!settitle, modera e confirma. Exige a palavra
 // de ativação do Controle por voz; sem ela a mensagem segue o chat normal.
 // Quem executa é a despachante única, que confere a autorização da origem.
 if e.kind=="chat"&&!e.simulated&&!p.bot_id.is_empty()&&e.user_id!=p.bot_id&&crate::model::permitted("moderator",&e.role){
  let cfg=crate::listen::Config::read(&rt.db,&p.id);
  let talk=rt.intents.interpret(&p,&e,crate::intents::Origin::Chat,&cfg.activation);
  match crate::intents::dispatch(&rt,&p,&e,crate::intents::Origin::Chat,talk).await{
   Ok(handled)=>{if handled{rt.log(&p.id,"module","Comando natural foi tratado antes das automações.","info");return}}
   Err(err)=>{rt.log(&p.id,"intents",&err,"error");return}
  }
 }
 // Fala do microfone vira comando na mesma despachante, com a origem de voz.
 // Uma fala que é comando administrativo não dispara também os fluxos de voz.
 if e.kind=="voice"&&!e.simulated&&p.modules["voice"]==true{
  let cfg=crate::listen::Config::read(&rt.db,&p.id);
  let talk=rt.intents.interpret(&p,&e,crate::intents::Origin::Voice,&cfg.activation);
  match crate::intents::dispatch(&rt,&p,&e,crate::intents::Origin::Voice,talk).await{
   Ok(handled)=>{if handled{rt.log(&p.id,"module","Comando natural foi tratado antes das automações.","info");return}}
   Err(err)=>{rt.log(&p.id,"voice",&err,"error");return}
  }
 }
 if e.kind=="voice"&&p.modules["voice"]!=true{rt.log(&p.id,"voice","Controle por voz desativado","info");return}
 // Evento de teste fica visível no histórico com status `ensaio`: o painel de
 // estatísticas conta só `info`, então simulação não infla seguidores/mensagens.
 if e.kind!="heartRate"{rt.log(&p.id,&e.kind,&format!("{}: {}",e.user,e.message),if e.simulated{"ensaio"}else{"info"});}
 rt.emit("platform-event",serde_json::to_value(&e).unwrap());
 if e.kind=="chat" {
 if let Some(reason)=crate::moderation::detect(&rt,&p,&e){rt.log(&p.id,"moderation",reason,"info");if let Err(err)=crate::moderation::act(&rt,&p,&e,reason).await{rt.log(&p.id,"moderation",&err,"error");}return}
 if let Some(reply)=crate::discord_engage::link_command(&rt,&p,&e){if let Err(err)=rt.send(&p,&e,&reply).await{rt.log(&p.id,"discord",&err,"error");}return}
 crate::discord::mirror_chat(&rt,&p,&e);
 }
 if matches!(e.kind.as_str(),"follow"|"subscription"|"resub"|"gift"|"cheer"|"raid"){crate::discord::notify(&rt,&p,&e.kind,&e);crate::alerts::fire(&rt,&p,&e);crate::chat_overlay::event(&rt,&p,&e);crate::emote_burst::from_event(&rt,&p,&e);}
 if (e.kind=="live"||e.kind=="unlive")&&!e.simulated{
  let (rt2,p2,on)=(rt.clone(),p.clone(),e.kind=="live");
  tokio::spawn(async move{crate::discord::live_alert(&rt2,&p2,on);});
 }
 // Ensaio (rehearsal) também mexe nos rótulos — só nos campos de exibição,
 // como dentro de on_event. Simulação simples da API continua bloqueada.
 if matches!(e.kind.as_str(),"follow"|"subscription"|"resub"|"gift"|"cheer"|"raid")&&(!e.simulated||e.rehearsal){
  let (rt2,p2,e2)=(rt.clone(),p.clone(),e.clone());
  tokio::spawn(async move{
   let amount=e2.data["viewers"].as_i64().or(e2.data["bits"].as_i64()).or(e2.data["total"].as_i64()).unwrap_or(e2.data["cumulative_months"].as_i64().unwrap_or(1));
   crate::labels::on_event(&rt2,&p2,&e2.kind,&e2.user,amount,e2.data["cumulative_months"].as_i64().unwrap_or(0),e2.rehearsal).await;
  });
 }
 let history=rt.conversation.lock().unwrap().receive(&e);
 rt.live.record(&p.id,&e);
 crate::chat_extras::sound(&rt,&p,&e);
 match crate::chat_extras::response(&rt,&p,&e){Ok(Some((text,reply)))=>{let f=Flow{reply_to:reply,profile_id:p.id.clone(),name:"Resposta TXT".into(),trigger:Trigger{kind:"chat".into(),..Default::default()},actions:vec![],..Default::default()};if let Err(err)=rt.send_with(&p,&e,&text,Some(&f)).await{rt.log(&p.id,"txt",&err,"error");}rt.log(&p.id,"txt","Regra por palavra respondeu; automações não processaram esta mensagem.","info");return},Err(err)=>{rt.log(&p.id,"txt",&err,"error");return},_=>{}}
 if e.kind=="chat" {
 match modules::chat(&rt,&p,&e) {
 Ok(Some(reply))=>{if let Err(err)=rt.send(&p,&e,&reply).await{rt.log(&p.id,"module",&err,"error");}rt.log(&p.id,"module","Comando do módulo respondeu; automações não processaram esta mensagem.","info");return},
 Err(err)=>{rt.log(&p.id,"module",&err,"error");return},_=>{}
 }
 }
 // Resgate com vínculo de voz pertence ao motor de resgates de voz (fila,
 // confirmação da troca e restauração). A validação é rápida e não rede: as
 // automações do mesmo reward seguem cumprindo o resto pelo caminho normal.
 if crate::voice_redemptions::recorded(&rt,&p.id,&e){rt.log(&p.id,"voiceResgate","Resgate já registrado; nenhuma automação repetida","info");return}
 let mut voice_owned=false;
 if e.kind=="redemption"&&!e.simulated&&!e.rehearsal{
  let claim=crate::voice_redemptions::on_redemption(&rt,&p,&e).await;
  if claim.as_ref().is_some_and(|s|s.starts_with("Resgate repetido")){return}
  voice_owned=claim.is_some();
 }
 // Comando do chat que troca a voz usa o mesmo serviço (fila, duração,
 // restauração) — nunca é tratado como resgate de pontos.
 if e.kind=="chat"&&!e.simulated{
  crate::voice_redemptions::on_chat(&rt,&p,&e).await;
 }
 let matched:Vec<Flow>=rt.db.flows(&p.id).unwrap_or_default().into_iter().filter(|f|f.enabled&&(matches(&f.trigger,&e)||(e.kind=="timer"&&f.trigger.kind=="timer"&&e.data["timerId"]==f.id))).collect();
 let mut ready:Vec<Flow>=Vec::new();
 for f in matched {
 if e.kind=="timer"&&!e.simulated&&!crate::timers::event_active(&rt,&e){continue}
 let allowed={
 let mut cd=rt.cooldowns.lock().unwrap();
 cd.retain(|_,t|t.elapsed()<Duration::from_secs(86400));
 let (global,user)=cooldown_keys(&p.id,&f,&e);
 let blocked=cd.get(&global).is_some_and(|t|t.elapsed().as_secs()<f.trigger.cooldown)||cd.get(&user).is_some_and(|t|t.elapsed().as_secs()<f.trigger.user_cooldown);
 if !blocked{cd.insert(global,Instant::now());cd.insert(user,Instant::now());} !blocked
 };
 if !allowed{rt.log(&p.id,"cooldown",&format!("{} está em intervalo",f.name),"info");continue}
 let f=match crate::action_library::resolve(&rt.db,&f){Ok(f)=>f,Err(err)=>{
  let kinds=f.actions.iter().map(|a|a.kind.clone()).collect::<Vec<_>>();let id=rt.runs.start(&p.id,&f.id,&f.name,&kinds,false);rt.runs.attach_event(&id,&e,false);rt.runs.fail(&id,None,&err);rt.runs.finish(&id,"FAILED");rt.log(&p.id,"run",&err,"error");continue
 }};
 ready.push(f);
 }
 if ready.is_empty()&&e.kind=="chat"&&!e.simulated&&e.message.starts_with('!'){
  rt.log(&p.id,"flow",&format!("Nenhuma automação ativa casou com {}",e.message.split_whitespace().next().unwrap_or("")),"info");
 }
 // Reservar o resgate antes de qualquer ação de voz, inclusive quando a lista
 // do Voicemod estiver indisponível. Falhar nunca libera confirmação genérica.
 if !voice_owned&&e.kind=="redemption"&&!e.simulated&&!e.rehearsal&&ready.iter().any(|f|f.actions.iter().any(|a|{let raw=if a.target.trim().is_empty(){a.text.trim()}else{a.target.trim()};a.enabled&&a.kind=="voiceFx"&&(!crate::voice_fx::EFFECTS.contains(&raw.to_lowercase().as_str())||crate::voice_redemptions::legacy_voice(&rt,&p.id,raw).is_some())})){
  voice_owned=true;
  match crate::voice_redemptions::prepare_flow(&rt,&p,&e){Ok(true)=>{},Ok(false)=>return,Err(err)=>{rt.log(&p.id,"voiceResgate",&err,"error");return}}
 }
 let publisher=responder(&ready);
 // Totais do canal uma vez por alerta, para {{followerCount}} e {{subCount}}.
 let counts=if !ready.is_empty()&&matches!(e.kind.as_str(),"follow"|"subscription"|"resub"|"gift")&&!e.simulated{Some(crate::twitch_ops::channel_counts(&rt,&p).await)}else{None};
 let mut any_ok=false;
 let mut all_ok=!ready.is_empty();
 for f in ready {
  let answers=publisher.as_ref().is_none_or(|id|id==&f.id);
  if execute_flow(&rt,&p,&e,&f,answers,&history,counts.as_ref(),false,None).await{any_ok=true;}else{all_ok=false;}
 }

 // Resgate cumprido só quando ao menos uma automação terminou tudo: sem
 // permissão nova, o erro pede a reautorização em vez de falhar calado. O ID
 // que a Helix espera é o do resgate no payload (data.id), não o message_id
 // da mensagem EventSub — `e.id` é a mensagem, e cumprir com ele falha.
 if voice_owned{crate::voice_redemptions::finish_flow(&rt,&p,&e,all_ok).await;}
 if any_ok&&!voice_owned&&e.kind=="redemption"&&!e.simulated{
  let (rt2,p2)=(rt.clone(),p.clone());
  let (reward,rid)=(e.data["reward"]["id"].as_str().unwrap_or("").to_owned(),e.data["id"].as_str().unwrap_or("").to_owned());
  tokio::spawn(async move{
   if rid.is_empty(){rt2.log(&p2.id,"redemption","Resgate sem ID no payload: não há como marcar como cumprido.","error");return}
   if let Err(err)=crate::twitch_ops::fulfill_redemption(&rt2,&p2,&reward,&rid).await{rt2.log(&p2.id,"redemption",&err,"error");}else{rt2.log(&p2.id,"redemption","Resgate marcado como cumprido","success");}
  });
 }
}
 /// Executa um fluxo com identidade própria: mesmo caminho para eventos reais e testes.
 /// Devolve true quando todas as ações terminaram (base do resgate cumprido).
 pub async fn execute_flow(rt:&Arc<Runtime>,p:&Profile,e:&Event,f:&Flow,answers:bool,history:&[Value],counts:Option<&(Option<i64>,Option<i64>)>,test:bool,test_vars:Option<Value>)->bool{
  let kinds=f.actions.iter().map(|a|a.kind.clone()).collect::<Vec<_>>();
  let exec=rt.runs.start(&p.id,&f.id,&f.name,&kinds,test);
  execute_flow_with_run(rt,p,e,f,answers,history,counts,test,test_vars,exec).await
 }
 /// Executa um fluxo sobre uma execução já registrada. `flow.test` cria a execução
 /// antes de responder justamente para devolver o mesmo id que o motor vai usar;
 /// sem isto a tela acompanharia um registro parado e o cancelamento miraria outro.
 pub async fn execute_flow_with_run(rt:&Arc<Runtime>,p:&Profile,e:&Event,f:&Flow,answers:bool,history:&[Value],counts:Option<&(Option<i64>,Option<i64>)>,test:bool,test_vars:Option<Value>,exec:String)->bool{
  if rt.runs.cancelled(&exec){rt.runs.finish(&exec,"CANCELLED");return false}
  rt.runs.attach_event(&exec,e,test);
  let prepared=match crate::action_library::resolve(&rt.db,f){Ok(flow)=>flow,Err(err)=>{rt.runs.fail(&exec,None,&err);rt.runs.finish(&exec,"FAILED");rt.log(&p.id,"run",&err,"error");return false}};
  let f=&prepared;rt.runs.prepared_steps(&exec,&f.actions.iter().map(|a|a.kind.clone()).collect::<Vec<_>>());
  let short=rt.runs.short_of(&exec);
  let testing=test||e.rehearsal||e.data["botliveTest"]==true;
  rt.log(&p.id,"run",&format!("Execução {short} iniciada ({} · {} · evento {})",f.name,e.kind,e.id.chars().take(8).collect::<String>()),"info");
  let mut ev=e.clone();ev.data["botliveTest"]=json!(testing);ev.data["execId"]=json!(exec.clone());
  let e=&ev;
  let mut completed=true;
  // Execução de teste conta como ensaio: o painel de comandos lê só `info`.
  rt.log(&p.id,"flow",&format!("Iniciando {}",f.name),if testing{"ensaio"}else{"info"});
  if !answers&&replies(&f){rt.log(&p.id,"action",&format!("{} · Outra automação já respondeu esta mensagem; os demais efeitos continuam",f.name),"info")}
  let count=if f.counter{match if e.simulated||testing{crate::command_counter::get(&rt.db,&p.id,&f.id).and_then(|n|n.checked_add(1).ok_or("Contador excedeu o limite".into()))}else{crate::command_counter::change(&rt.db,&p.id,&f.id,None)}{Ok(n)=>Some(n),Err(err)=>{rt.log(&p.id,"counter",&err,"error");rt.runs.fail(&exec,None,&err);rt.runs.finish(&exec,"FAILED");return false}}}else{None};
  if let Some(n)=count{if !e.simulated&&!testing{rt.emit("command-counter",json!({"profileId":p.id,"id":f.id,"value":n}));}}
  let mut variables=match crate::variables::Context::new(&rt.db,&p,&e,Some(&f),rt.spotify.now(&p.id)){Ok(v)=>v,Err(err)=>{rt.log(&p.id,"variables",&err,"error");rt.runs.fail(&exec,None,&err);rt.runs.finish(&exec,"FAILED");return false}};
  if let Some(n)=count{variables.set_command_count(n);}
  if let Some((followers,subs))=counts{variables.set("followerCount",followers.map_or(serde_json::Value::String(String::new()),|n|serde_json::json!(n)));variables.set("subCount",subs.map_or(serde_json::Value::String(String::new()),|n|serde_json::json!(n)));}
  // No ensaio o áudio do fluxo toca de verdade (linha real do app): é efeito local
  // e é justamente o que o streamer quer conferir antes da live.
  if !testing||ensaio(&e){crate::chat_extras::play_flow(&rt,&p,&f,&e);}
  variables.set("execution.id",json!(exec.clone()));
  if testing{if let Some(vars)=test_vars.and_then(|v|v.as_object().cloned()){for (k,v) in vars{variables.set(&k,v.clone());}}}
  let mut ctl=Ctl{skip_next:false,stop:false};
  for (i,a) in f.actions.iter().enumerate(){
   if rt.runs.cancelled(&exec){rt.log(&p.id,"run",&format!("Execução {short} cancelada"),"info");rt.runs.finish(&exec,"CANCELLED");return false;}
   if ctl.skip_next{ctl.skip_next=false;rt.log(&p.id,"action",&format!("{} · etapa {} pulada pela condição",f.name,i+1),"info");rt.runs.step(&exec,i,"SKIPPED");continue}
   if !a.enabled{rt.log(&p.id,"action",&format!("{} · etapa {} pulada",f.name,i+1),"info");rt.runs.step(&exec,i,"SKIPPED");continue}
   if testing&&test_skipped(a.kind.as_str(),a.target.as_str(),ensaio(&e)){
    // A etapa pulada pelo teste não pode deixar as seguintes no escuro: o que
    // ela definiria vira placeholder local (salvo se o teste já injetou o
    // valor), para a mensagem de confirmação ser ensaiada sem "Variável ausente".
    if a.kind=="twitch"&&a.tw_op=="clip"&&variables.render("{{local.clipUrl}}").is_err(){
     variables.set("local.clipUrl",json!("https://clips.twitch.tv/clipe-de-teste"));
    }
    rt.log(&p.id,"action",&format!("{} · teste pulou {}",f.name,a.kind),"info");rt.runs.step(&exec,i,"SKIPPED");continue}
   if !answers&&matches!(a.kind.as_str(),"chat"|"ai"|"ai.generate"){continue}
   if e.kind=="timer"&&!e.simulated&&!crate::timers::event_active(&rt,&e){break}
   if !a.condition.is_empty()&&!e.message.to_lowercase().contains(&a.condition.to_lowercase()){continue}
   rt.runs.step(&exec,i,"RUNNING");
   let result=if a.kind=="wait"{Ok(action(&rt,&p,&e,a,&mut variables,&history,&f,&exec,i,&mut ctl).await)}else{tokio::time::timeout(Duration::from_secs(65),action(&rt,&p,&e,a,&mut variables,&history,&f,&exec,i,&mut ctl)).await};
   match result{
   Ok(Ok(()))=>{rt.log(&p.id,"action",&format!("{} · {}",f.name,a.kind),"success");rt.runs.succeed(&exec,i);}
   Ok(Err(err))=>{if err=="Execução cancelada"{rt.runs.step(&exec,i,"CANCELLED");rt.runs.finish(&exec,"CANCELLED");rt.log(&p.id,"run",&format!("Execução {short} cancelada"),"info");return false;}rt.log(&p.id,"action",&format!("{} · {err}",f.name),"error");rt.runs.fail(&exec,Some(i),&err);completed=false;break},
   Err(_)=>{rt.log(&p.id,"action","A ação excedeu o tempo permitido","error");rt.runs.fail(&exec,Some(i),"A ação excedeu o tempo permitido");completed=false;break}
   }
   if ctl.stop{break}
  }
  let status=if ctl.stop{"STOPPED_BY_CONDITION"}else if completed{"COMPLETED"}else{"FAILED"};
  rt.runs.finish(&exec,status);
  rt.log(&p.id,"run",&format!("Execução {short} {status}"),"info");
  completed&&!ctl.stop
 }
/// Ações que publicam a resposta no chat ou produzem o texto que a ação de chat envia.
const REPLY:&[&str]=&["chat","ai","ai.generate"];
/// True quando a automação tem alguma ação de resposta no chat.
fn replies(f:&Flow)->bool{f.actions.iter().any(|a|REPLY.contains(&a.kind.as_str()))}
/// Etapas que o teste nunca executa: publicam no chat, alteram a live (inclusive a
/// voz) ou chamam serviços de fora. O teste só prova a lógica — sequência, espera e
/// condição. No ensaio de comando a resposta de chat é a exceção: ela roda e vira
/// `[Simulação]` no Histórico, para o streamer ver o que o bot diria sem publicar.
const TEST_SKIP:&[&str]=&["chat","ai","ai.generate","discord","webhook","memory","points","punish","twitch","tts","obs","overlay","script","voiceFx"];
/// True quando a etapa fica de fora do teste: ou é externa, ou escreve variável
/// fora do escopo local (que é o único que o teste pode gravar sem efeito real).
fn test_skipped(kind:&str,target:&str,rehearsal:bool)->bool{
 if rehearsal&&kind=="chat"{return false}
 if TEST_SKIP.contains(&kind){return true}
 kind.starts_with("variable.")&&matches!(crate::variables::target(target),Ok((scope,_)) if scope!="local")
}
/// Ensaio no funil: evento de teste simulado E marcado como rehearsal — o único que
/// executa a lógica com o externo barrado. Rehearsal sem simulated é o "teste rápido"
/// do `flow.test`, que nunca entra no funil e não pode disparar nada de verdade.
pub fn ensaio(e:&Event)->bool{e.simulated&&e.rehearsal}
/// Fase do intervalo: ensaio (simulado ou rehearsal) tem bucket próprio — testar um
/// comando nunca queima o intervalo da live (decisão 3 do Modo Ensaio).
fn cooldown_phase(e:&Event)->&'static str{if e.simulated||e.rehearsal{"ensaio"}else{"live"}}
/// Chaves do intervalo (global e por pessoa) de um fluxo para um evento. O funil e o
/// pré-check do `flow.rehearse` usam estas mesmas, para o ensaio ver a regra da live.
pub fn cooldown_keys(p:&str,f:&Flow,e:&Event)->(String,String){
 let global=format!("{}:{}:{}",p,f.id,cooldown_phase(e));
 (global.clone(),format!("{global}:{}",e.user_id))
}
/// True quando o fluxo está fora do intervalo. Só consulta: o bucket é consumido pelo
/// funil no disparo, e o pré-check do ensaio não pode adiantar o bloqueio da live.
pub fn cooldown_ready(rt:&Runtime,p:&str,f:&Flow,e:&Event)->bool{
 let cd=rt.cooldowns.lock().unwrap();let (global,user)=cooldown_keys(p,f,e);
 !cd.get(&global).is_some_and(|t|t.elapsed().as_secs()<f.trigger.cooldown)
  &&!cd.get(&user).is_some_and(|t|t.elapsed().as_secs()<f.trigger.user_cooldown)
}
/// Escolhe qual automação publica a resposta quando várias casam na mesma mensagem.
/// A ordem é a do tipo do gatilho (comando, chamada pelo nome, contém, mensagem e os
/// demais), depois o gatilho mais específico (menos opções e texto mais longo) e, no
/// empate, a posição na lista do perfil. Sem concorrência devolve None e todos respondem.
pub(crate) fn responder(flows:&[Flow])->Option<String>{
 if flows.len()<2{return None}
 let rank=|kind:&str|match kind{"command"=>0,"mention"=>1,"contains"=>2,"voice"=>3,"chat"=>4,_=>5};
 let mut best:Option<((usize,usize,usize),usize)>=None;
 for (i,f) in flows.iter().enumerate(){
  let options=f.trigger.pattern.split(',').map(str::trim).filter(|s|!s.is_empty()).count().max(1);
  let candidate=((rank(&f.trigger.kind),options,usize::MAX-f.trigger.pattern.len()),i);
  if best.is_none_or(|b|candidate<b){best=Some(candidate)}
 }
 best.map(|(_,i)|flows[i].id.clone())
}
/// Controle da sequência dentro de uma execução: pular a próxima ou parar.
pub struct Ctl{pub skip_next:bool,pub stop:bool}
async fn action(rt:&Arc<Runtime>,p:&Profile,e:&Event,a:&Action,variables:&mut crate::variables::Context,history:&[Value],f:&Flow,exec:&str,step:usize,ctl:&mut Ctl)->Result<(),String>{
 let text=if a.kind=="variable.delete"{String::new()}else if a.kind=="script"{a.text.clone()}else{variables.render(&a.text)?};
 if a.kind.starts_with("variable."){variables.change(&rt.db,p,e,&a.target,a.kind.trim_start_matches("variable."),crate::variables::typed(&text))?;return Ok(())}
 if blocked(&text,p)&&matches!(a.kind.as_str(),"chat"|"tts"|"overlay"|"discord"){return Err("Conteúdo bloqueado".into())}
 // Simulação da API nunca executa efeito nem muda estado persistido; o ensaio
 // (rehearsal) roda a lógica do fluxo e deixa o TEST_SKIP barrar o externo.
 if e.simulated&&!e.rehearsal && a.kind!="chat" {if matches!(a.kind.as_str(),"ai"|"ai.generate"){crate::ai::save_response(variables,rt,p,e,a,"[Prévia: resposta contextual da IA]",false)?;}rt.log(&p.id,"simulation",&format!("Executaria {}: {}",a.kind,text.chars().take(200).collect::<String>()),"success");return Ok(())}
 match a.kind.as_str(){
 "punish"=>crate::moderation::punish(rt,p,e,a,&text,Some(&mut *variables)).await,
 "twitch"=>crate::twitch_ops::run(rt,p,e,a,&text,&f.trigger.pattern,Some(variables)).await.map(|_|()),
 "obs"=>{let num=a.text.trim().parse::<f64>().unwrap_or(0.0);match crate::obs::execute_configured(rt,p,&a.obs_op,&a.obs_target,num,a.obs_duration,Some((exec,step)),&crate::obs::Options{scene:a.obs_scene.clone(),filter:a.obs_filter.clone(),content:text.clone()}).await{Ok(done)=>{rt.log(&p.id,"obs",&done,"success");Ok(())}Err(err)=>Err(err)}}
 "chat"=>rt.send_with(p,e,&text,Some(f)).await,
 "ai"|"ai.generate"=>{
 let opts=crate::ai::Options{
  knowledge:if a.knowledge(&p.ai){crate::knowledge::context_enabled(&rt.base,p,Some(e),&e.message)}else{String::new()},
  live:rt.live.summary(&p.id),
  speech:crate::speech::summary(&rt.db,&p.id),
  anchor:a.anchor(&p.ai).to_owned(),length:a.length(&p.ai).to_owned(),
  no_repeat:a.no_repeat(&p.ai),style:a.ai_style.clone(),
  emotes:crate::emotes::list(&rt.db,&p.id),
 };
 let (output,success)=match ai::conversation(&rt.http,&rt.base,p,e,&text,history,&opts).await{
  Ok(answer)=>(answer,true),Err(err)=>{
   let fallback=a.ai_fallback.trim();
   if fallback.is_empty(){ai::save_response(variables,rt,p,e,a,"",false)?;return Err(err)}
   // Resposta de reserva: os dados verificados já foram consultados antes; a
   // frase determinística segue adiante e o motivo real fica no Histórico.
   rt.log(&p.id,"ai",&format!("{} · IA indisponível: resposta de reserva usada ({err})",f.name),"warn");
   (fallback.to_owned(),false)
  }
 };
 if blocked(&output,p){return Err("Resposta bloqueada pelas restrições do perfil".into())}
 ai::save_response(variables,rt,p,e,a,&output,success)?;
 if a.kind=="ai"{rt.send_with(p,e,&output,Some(f)).await?;}
 if p.ai.remember && e.kind=="chat" {let _lock=rt.vault_lock.lock().unwrap();rt.db.profile(&p.id)?;let platform=if crate::discord::from_discord(e).is_some(){"discord"}else{p.platform.as_str()};vault::record_interaction(&rt.base,&p.id,platform,&e.user_id,&e.user,&e.message)?;}
  if p.ai.learn_facts && e.kind=="chat" {
   // Aprender é opt-in e reusa a mesma conversa: a chamada extra só acontece
   // quando a fala parece trazer fato, e nada é gravado sem sair um fato.
   let platform=if crate::discord::from_discord(e).is_some(){"discord"}else{p.platform.as_str()};
   match crate::ai::extract_fact(&rt.http,p,&e.message).await {
    Ok(Some(fact))=>{let _lock=rt.vault_lock.lock().unwrap();if let Err(err)=vault::record_fact(&rt.base,&p.id,platform,&e.user_id,&e.user,&fact){rt.log(&p.id,"ai",&format!("Não guardei o fato sobre {}: {err}",e.user),"warn")}}
    Ok(None)=>{}
    Err(err)=>rt.log(&p.id,"ai",&format!("Não aprendi o fato sobre {}: {err}",e.user),"warn"),
   }
  }
 Ok(())
 },
 "memory"=>{let _lock=rt.vault_lock.lock().unwrap();rt.db.profile(&p.id)?;vault::write(&rt.base,&p.id,&variables.render(&a.target)?,&text,true)},
 "delay"=>{tokio::time::sleep(Duration::from_millis(a.value.clamp(0,30000) as u64)).await;Ok(())},
 "condition"=>{let (ok,resolved)=variables.eval_rule(&a.cond_var,&a.cond_op,&a.cond_value)?;let short=rt.runs.short_of(exec);let op_pt=match a.cond_op.as_str(){"equals"=>"igual a","not_equals"=>"diferente de","greater_than"=>"maior que","greater_or_equal"=>"maior ou igual a","less_than"=>"menor que","less_or_equal"=>"menor ou igual a","contains"=>"contém","not_contains"=>"não contém","is_empty"=>"vazio","is_not_empty"=>"não vazio",_=>a.cond_op.as_str()};if ok{rt.log(&p.id,"condition",&format!("[{short}] {} {} {} → verdadeiro ({})",a.cond_var,op_pt,a.cond_value,resolved),"info");rt.runs.step(exec,step,"TRUE");}else if a.cond_false=="skip"{ctl.skip_next=true;rt.log(&p.id,"condition",&format!("[{short}] {} {} {} → falso ({}); pula a próxima",a.cond_var,op_pt,a.cond_value,resolved),"info");rt.runs.step(exec,step,"FALSE");}else{ctl.stop=true;rt.log(&p.id,"condition",&format!("[{short}] {} {} {} → falso ({}); para o fluxo",a.cond_var,op_pt,a.cond_value,resolved),"info");rt.runs.step(exec,step,"FALSE");}Ok(())},
 "wait"=>{let total=a.value.clamp(1,3600000) as u64;rt.runs.step(exec,step,"WAITING");let mut left=total;while left>0{if rt.runs.cancelled(exec){rt.runs.step(exec,step,"CANCELLED");return Err("Execução cancelada".into())}let nap=left.min(250);tokio::time::sleep(Duration::from_millis(nap)).await;left-=nap;}rt.runs.step(exec,step,"SUCCESS");Ok(())},
 "overlay"=>{rt.emit("overlay",json!({"profileId":p.id,"text":text}));Ok(())},
 "tts"=>{if p.modules["tts"]!=true{return Err("Ative o módulo Texto para voz".into())}crate::tts::speak(rt,&p.id,&text).await?;Ok(())},
 "points"=>{if p.modules["points"]!=true{return Err("Ative o módulo de pontos".into())}modules::change_points(rt,&p.id,&e.user_id,a.value)?;Ok(())},
 "webhook"|"discord"=>{
 let target=if a.kind=="discord"{if p.modules["discord"]!=true{return Err("Ative o módulo Discord".into())}crate::secrets::get(&p.id,"discord_webhook")?}else{a.target.clone()};
 ai::validate_url(&target)?;
 let payload=if a.kind=="discord"{json!({"content":text,"allowed_mentions":{"parse":[]}})}else{json!({"text":text,"user":e.user,"channel":p.channel})};
 let res=rt.http.post(target).json(&payload).send().await.map_err(|_|"Não foi possível chamar o webhook")?;
 if !res.status().is_success(){return Err(format!("Webhook retornou HTTP {}",res.status().as_u16()))}Ok(())
 },
 "script"=>{
 let mut engine=rhai::Engine::new();engine.set_max_operations(10000);engine.set_max_expr_depths(32,16);engine.set_max_string_size(16000);engine.set_max_array_size(1000);engine.set_max_map_size(100);
 let mut scope=rhai::Scope::new();scope.push_constant("user",e.user.clone());scope.push_constant("message",e.message.clone());scope.push_constant("channel",p.channel.clone());
 let reply=engine.eval_with_scope::<String>(&mut scope,&a.text).map_err(|_|"O script falhou ou ultrapassou os limites")?;
 rt.send_with(p,e,&reply,Some(f)).await
 },
 "followAge"=>{
  // Consulta real da Twitch (followed_at): serve para follows anteriores à
  // instalação e não inventa nada. O alvo é quem enviou, ou o @nome citado —
  // com volta para quem enviou quando não há citação. Cada desfecho vira uma
  // variável local: autorização recusada nunca vira "não segue".
  let mention=a.target.trim()=="mention";
  let mut login=e.user.clone();
  let mut uid=e.user_id.clone();
  if mention{
   for w in e.message.split_whitespace(){
    if let Some(l)=w.strip_prefix('@'){
     let cleaned=l.trim_matches(|c:char|!c.is_alphanumeric()&&c!='_').to_lowercase();
     if cleaned.len()>1{login=cleaned;uid=String::new();break}
    }
   }
  }
  let info=crate::twitch_ops::follow_age(rt,p,&login,&uid).await;
  variables.change(&rt.db,p,e,"local.followResult","set",json!(info.result.clone()))?;
  variables.change(&rt.db,p,e,"local.followSince","set",json!(info.since.clone()))?;
  variables.change(&rt.db,p,e,"local.followAge","set",json!(info.age.clone()))?;
  variables.change(&rt.db,p,e,"local.followNote","set",json!(info.note.clone()))?;
  let detail=if info.result=="ok"{format!("{} segue há {} (desde {})",login,info.age,info.since)}else{format!("{}: {}",login,info.note)};
  rt.log(&p.id,"followAge",&format!("{} · {}",f.name,detail),if info.result=="ok"{"success"}else{"warn"});
  Ok(())
 },
 "voiceFx"=>{
 let raw=if a.target.trim().is_empty(){a.text.clone()}else{a.target.clone()};
 let raw=raw.trim().to_owned();
 let effect=raw.to_lowercase();
 let secs=a.value.clamp(0,3600) as u64;
 // 1) Voz real do Voicemod escolhida direto na automação: o id da voz nunca
 //    muda de significado por causa do nome.
 if let Ok(known_name)=crate::voicemod::voice_known(rt,&raw){
  let label=if a.text.trim().is_empty(){known_name}else{a.text.trim().to_owned()};
  let msg=crate::voice_redemptions::apply_for_event(rt,&p,e,&raw,&label,secs).await?;
  rt.log(&p.id,"voiceFx",&format!("{} · {msg} (via Voicemod)",f.name),"success");
  return Ok(());
 }
 // 2) Efeito antigo (fina, robô…) com mapeamento explícito do dono — nunca
 //    por suposição de nome.
 if let Some(mapped)=crate::voice_redemptions::legacy_voice(rt,&p.id,&effect){
  let msg=crate::voice_redemptions::apply_for_event(rt,&p,e,&mapped,&effect,secs).await?;
  rt.log(&p.id,"voiceFx",&format!("{} · {msg} (via Voicemod, efeito antigo “{effect}”)",f.name),"success");
  return Ok(());
 }
 // 3) Motor interno antigo: caminho preservado para quem ainda usa.
 if crate::voice_fx::EFFECTS.contains(&effect.as_str()){
  if !rt.voice_fx.is_running(){return Err("Os efeitos internos estão parados nesta máquina. Troque para uma voz do Voicemod (regras de voz ou etapa Mudar minha voz) ou inicie o motor interno em Voz da live.".into())}
  let gen=rt.voice_fx.set_effect(rt,&p.id,&effect)?["gen"].as_u64().unwrap_or(0);
  if secs>0{
   let rt2=rt.clone();let pid=p.id.clone();
   tokio::spawn(async move{tokio::time::sleep(Duration::from_secs(secs)).await;rt2.voice_fx.revert_if(&rt2,&pid,gen);});
  }
  let when=if secs>0{format!("{secs}s")}else{"∞".into()};
  rt.log(&p.id,"voiceFx",&format!("{} · voz {effect} por {when}",f.name),"success");
  Ok(())
 }else{
  Err(format!("“{raw}” não é uma voz do Voicemod nem um efeito antigo mapeado. Escolha uma voz do Voicemod nesta etapa ou mapeie o efeito em Voicemod › Avançado."))
 }
 },
 _=>Err("Ação desconhecida".into())
 }
}
#[cfg(test)] mod tests {
 use super::*;
 // O Tauri rejeita nomes com ponto; o app recebe hifenizado e o WS, pontilhado.
 #[test]
 fn nomes_de_evento_do_app_respeitam_o_alfabeto_do_tauri(){
  for k in ["audio.play","audio.feedback","audio.stopLocal","chat.deleteUser","spotify.now","activity","command-counter"]{
   let n=app_event_name(k);
   assert!(n.chars().all(|c|c.is_ascii_alphanumeric()||" -/_:".contains(c)),"{k} => {n} fora do alfabeto do Tauri");
  }
  assert_eq!(app_event_name("audio.play"),"audio-play");
  assert_eq!(app_event_name("activity"),"activity","nomes sem ponto continuam iguais");
 }
 fn f(name:&str,kind:&str,pattern:&str,actions:&[&str])->Flow {
  serde_json::from_value(json!({"id":uuid::Uuid::new_v4(),"profileId":uuid::Uuid::new_v4(),"name":name,"enabled":true,
  "trigger":{"kind":kind,"pattern":pattern},
  "actions":actions.iter().map(|k|json!({"kind":k,"text":"Oi"})).collect::<Vec<Value>>()})).unwrap()
 }
 #[test] fn only_the_most_specific_trigger_publishes_when_several_match() {
  let comando=f("Comando","command","!oi",&["chat"]);
  let contem=f("Contém","contains","oi, ola",&["overlay","chat"]);
  let chamada=f("Chamada","mention","bot",&["chat"]);
  let unico=f("Único","command","!oi",&["chat"]);
  assert!(responder(std::slice::from_ref(&unico)).is_none(),"sem concorrência todo mundo responde");
  assert_eq!(responder(&[contem.clone(),comando.clone(),chamada.clone()]).unwrap(),comando.id,"comando vence por tipo do gatilho");
  let mais=f("Detalhado","command","!oi tudo",&["chat"]);
  assert_eq!(responder(&[comando.clone(),mais.clone()]).unwrap(),mais.id,"o gatilho mais específico vence");
  assert_eq!(responder(&[mais.clone(),comando.clone()]).unwrap(),mais.id,"a posição na lista não inverte a especificidade");
  let primeiro=f("Primeiro","command","!oi",&["chat"]);
  let segundo=f("Segundo","command","!oi",&["chat"]);
  assert_eq!(responder(&[primeiro.clone(),segundo.clone()]).unwrap(),primeiro.id,"no empate vale a ordem da lista");
  let varias=f("Variações","command","!oi, !ola, !eai",&["chat"]);
  assert_eq!(responder(&[varias.clone(),comando.clone()]).unwrap(),comando.id,"uma opção é mais específica que três");
 }
 #[test] fn only_reply_actions_are_held_back_from_the_losing_flow() {
  assert!(replies(&f("A","command","!a",&["chat"])));
  assert!(replies(&f("B","command","!b",&["overlay","ai"])));
  assert!(replies(&f("C","command","!c",&["ai.generate"])));
  assert!(!replies(&f("D","command","!d",&["overlay","points","punish"])),"efeitos paralelos não são resposta");
 }
 fn e(simulated:bool,rehearsal:bool)->Event {
  Event{id:"e".into(),profile_id:"p".into(),kind:"chat".into(),user:"Teste".into(),user_id:"ensaio".into(),
   role:"everyone".into(),message:"!oi".into(),data:json!({}),simulated,rehearsal}
 }
 #[test] fn cooldown_do_ensaio_tem_bucket_proprio() {
  let fl=f("Comando","command","!oi",&["chat"]);
  let (live,_)=cooldown_keys("p",&fl,&e(false,false));
  let (ensaio,_)=cooldown_keys("p",&fl,&e(true,true));
  assert!(live.ends_with(":live"),"fase da live");
  assert!(ensaio.ends_with(":ensaio"),"fase do ensaio");
  assert_ne!(live,ensaio,"testar o comando não pode herdar nem queimar o intervalo da live");
 }
 #[test] fn ensaio_exige_simulado_e_rehearsal_juntos() {
  assert!(ensaio(&e(true,true)));
  assert!(!ensaio(&e(false,true)),"rehearsal sem simulated é o teste rápido do flow.test: nada externo roda");
  assert!(!ensaio(&e(true,false)));
  assert!(!ensaio(&e(false,false)));
 }
 #[test] fn ensaio_roda_a_resposta_e_a_logica_e_o_teste_rapido_pula_o_externo() {
  assert!(!test_skipped("chat","",true),"no ensaio a resposta roda e vira [Simulação] no Histórico");
  assert!(test_skipped("chat","",false),"no teste rápido a chat continua de fora");
  assert!(test_skipped("voiceFx","efeito",true),"a voz da live muda o áudio real: fora do teste");
  assert!(test_skipped("points","",true),"pontos não persistem em ensaio");
  assert!(test_skipped("variable.set","global.contador",true),"variável global não grava");
  assert!(!test_skipped("variable.set","local.resposta",true),"variável local roda no ensaio");
 }
}
