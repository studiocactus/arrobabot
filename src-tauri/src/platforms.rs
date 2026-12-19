use crate::{engine::Runtime,model::*,oauth};
use serde_json::{json,Value};
use std::{sync::Arc,time::Duration};
use futures_util::{StreamExt,SinkExt};
use tokio_tungstenite::{connect_async,tungstenite::Message};
pub async fn send(rt:&Runtime,p:&Profile,text:&str)->Result<(),String>{send_as(rt,p,text,"chat","primary",None).await}
/// Publica no chat. Em Twitch aceita chat, announce (anúncio), pin (mensagem fixada) e shoutout (destaque de canal).
/// `reply` prende a mensagem normal no fio da que disparou; os demais envios não têm fio.
pub async fn send_as(rt:&Runtime,p:&Profile,text:&str,kind:&str,color:&str,reply:Option<&str>)->Result<(),String>{
 let kind=if SEND_TYPES.contains(&kind){kind}else{"chat"};
 let color=if SEND_COLORS.contains(&color){color}else{"primary"};
 let text:String=text.chars().take(450).collect();
 if p.platform!="twitch"{return plain(rt,p,&text).await}
 match kind {
  "announce"=>announce(rt,p,&text,color).await,
  "pin"=>{let token=oauth::token(&rt.http,p,"bot").await?;chat_message(rt,p,&token,&text,true,None).await},
  "shoutout"=>shoutout(rt,p,&text).await,
  _=>{let token=oauth::token(&rt.http,p,"bot").await?;chat_message(rt,p,&token,&text,false,reply).await}
 }
}
fn refused(kind:&str,status:u16)->String{
 match status {
  401=>format!("{kind} recusado. Autorize novamente as contas do bot e do canal em Perfis para conceder as permissões novas."),
  403=>format!("{kind} recusado: a conta precisa ser moderadora do canal."),
  429=>format!("{kind} recusado: a Twitch limitou os envios neste momento. Tente em instantes."),
  _=>format!("{kind} recusado: HTTP {status}. Confira autorização e permissões.")
 }
}
/// Corpo do envio de chat da Twitch. `reply_parent_message_id` é o que faz a resposta
/// abrir no fio da mensagem que disparou.
fn chat_body(p:&Profile,text:&str,pin:bool,reply:Option<&str>)->Value{
 let mut body=json!({"broadcaster_id":p.channel_id,"sender_id":p.bot_id,"message":text});
 if pin {body["pin"]=json!(true);}
 if let Some(id)=reply.filter(|id|!id.is_empty()){body["reply_parent_message_id"]=json!(id);}
 body
}
async fn chat_message(rt:&Runtime,p:&Profile,token:&str,text:&str,pin:bool,reply:Option<&str>)->Result<(),String>{
 if p.channel_id.is_empty()||p.bot_id.is_empty(){return Err("Autorize as contas do canal e do bot em Perfis antes de enviar".into())}
 if !p.channel_id.chars().all(|c|c.is_ascii_digit()){return Err("O ID do canal não é numérico. Reautorize a conta do canal em Perfis para preencher o ID correto.".into())}
 crate::twitch_ops::check_chat(rt,p,token).await?;
 let body=chat_body(p,text,pin,reply);
 let res=crate::helix::post(&rt.http,p,token,"chat/messages",&[]).json(&body).send().await.map_err(|_|"Não foi possível enviar a mensagem")?;
 let status=res.status().as_u16();
 if !res.status().is_success(){
  let detail=res.json::<Value>().await.ok()
   .and_then(|v|v["message"].as_str().or_else(||v["error"].as_str()).map(str::to_owned))
   .filter(|s|!s.is_empty())
   .map(|s|format!(" Motivo da Twitch: {s}"))
   .unwrap_or_default();
  let prefix=if pin{"Mensagem fixada recusada"}else{"Envio recusado"};
  return Err(format!("{prefix}: HTTP {status}.{detail} Confira a conta do bot, o ID do canal e as permissões."));
 }
 let v:Value=res.json().await.map_err(|_|"Resposta de envio inválida")?;
 if v["data"][0]["is_sent"]!=true{
  let code=v["data"][0]["drop_reason"]["code"].as_str().unwrap_or("");
  let why=v["data"][0]["drop_reason"]["message"].as_str().unwrap_or("");
  let hint=match code{
   "msg_duplicate"=>"A mensagem é idêntica à anterior enviada em menos de 30 s; varie o texto ou aguarde 30 s.",
   "followers_only_mode"=>"O canal está em modo só seguidores; o bot precisa seguir o canal ou ser moderador.",
   "subs_only_mode"=>"O canal está em modo só assinantes; torne o bot moderador do canal.",
   "verified_account"|"verified_phone_number"=>"O canal exige conta verificada; verifique o e-mail/telefone da conta do bot.",
   "user_banned"=>"A conta do bot está banida deste canal.",
   "user_timed_out"=>"A conta do bot está em timeout neste canal.",
   "slow_mode"=>"O canal está em modo lento; aguarde antes de enviar de novo.",
   "automod_held"=>"O AutoMod reteve a mensagem para revisão.",
   "msg_rejected"=>"A Twitch recusou o texto pelas regras do canal.",
   _=>"A Twitch não publicou a mensagem.",
  };
  let detail=if why.is_empty(){String::new()}else{format!(" ({why})")};
  return Err(format!("{hint}{detail}"))
 }
 Ok(())
}
async fn announce(rt:&Runtime,p:&Profile,text:&str,color:&str)->Result<(),String>{
 if p.channel_id.is_empty(){return Err("Autorize a conta do canal no perfil para enviar anúncios".into())}
 let mut status=0u16;let mut token_err:Option<String>=None;
 for account in ["bot","channel"] {
  let moderator=if account=="channel"{p.channel_id.as_str()}else{p.bot_id.as_str()};
  if moderator.is_empty(){continue}
  let token=match oauth::token(&rt.http,p,account).await {Ok(t)=>t,Err(err)=>{token_err=Some(err);continue}};
  let res=crate::helix::post(&rt.http,p,&token,"chat/announcements",&[("broadcaster_id",p.channel_id.as_str()),("moderator_id",moderator)])
   .json(&json!({"message":text,"color":color})).send().await.map_err(|_|"Não foi possível enviar o anúncio")?;
  if res.status().is_success(){return Ok(())}
  status=res.status().as_u16();
  if status!=401&&status!=403 {break}
 }
 if status==0 {return Err(token_err.unwrap_or_else(||"Autorize a conta do bot ou a conta do canal no perfil para enviar anúncios".into()))}
 Err(refused("Anúncio",status))
}
pub async fn shoutout(rt:&Runtime,p:&Profile,text:&str)->Result<(),String>{
 let login=text.trim().trim_start_matches('@').to_ascii_lowercase();
 if login.is_empty(){return Err("No destaque de canal, escreva na mensagem o canal de destino, como outrocanal".into())}
 if login.len()>25||!login.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'){return Err("No destaque de canal, a mensagem deve ser apenas o nome do canal de destino, sem espaços".into())}
 if p.channel_id.is_empty(){return Err("Autorize a conta do canal no perfil para enviar destaques".into())}
 let token=match oauth::token(&rt.http,p,"bot").await {Ok(t)=>t,Err(err)=>oauth::token(&rt.http,p,"channel").await.map_err(|_|err)?};
 let res=crate::helix::get(&rt.http,p,&token,"users",&[("login",login.as_str())]).send().await.map_err(|_|"Não foi possível consultar o canal de destino")?;
 if !res.status().is_success(){return Err(refused("Destaque",res.status().as_u16()))}
 let v:Value=res.json().await.map_err(|_|"Resposta de canal inválida")?;
 let target=v["data"][0]["id"].as_str().ok_or(format!("Canal de destino não encontrado: {login}"))?.to_owned();
 let mut status=0u16;let mut token_err:Option<String>=None;
 for account in ["bot","channel"] {
  let moderator=if account=="channel"{p.channel_id.as_str()}else{p.bot_id.as_str()};
  if moderator.is_empty(){continue}
  let token=match oauth::token(&rt.http,p,account).await {Ok(t)=>t,Err(err)=>{token_err=Some(err);continue}};
  let res=crate::helix::post(&rt.http,p,&token,"chat/shoutouts",&[("from_broadcaster_id",p.channel_id.as_str()),("to_broadcaster_id",target.as_str()),("moderator_id",moderator)])
   .send().await.map_err(|_|"Não foi possível enviar o destaque")?;
  if res.status().is_success(){return Ok(())}
  status=res.status().as_u16();
  if status!=401&&status!=403 {break}
 }
 if status==0 {return Err(token_err.unwrap_or_else(||"Autorize a conta do bot ou a conta do canal no perfil para enviar destaques".into()))}
 Err(refused("Destaque",status))
}
async fn plain(rt:&Runtime,p:&Profile,text:&str)->Result<(),String>{
 let token=oauth::token(&rt.http,p,"bot").await?;
 let req=match p.platform.as_str(){
 "youtube"=>{
 let chat=rt.db.module(&p.id,"youtube_chat");let id=chat.as_str().ok_or("Conecte uma transmissão ativa do YouTube")?;
 rt.http.post("https://www.googleapis.com/youtube/v3/liveChat/messages").query(&[("part","snippet")]).bearer_auth(token).json(&json!({"snippet":{"liveChatId":id,"type":"textMessageEvent","textMessageDetails":{"messageText":text}}}))
 },
 "kick"=>rt.http.post("https://api.kick.com/public/v1/chat").bearer_auth(token).json(&json!({"broadcaster_user_id":p.channel_id.parse::<u64>().map_err(|_|"Informe o ID numérico do canal Kick")?,"content":text,"type":"bot"})),
 _=>return Err("Plataforma desconhecida".into())
 };
 let res=req.send().await.map_err(|_|"Não foi possível enviar a mensagem")?;
 if !res.status().is_success(){return Err(format!("Envio recusado: HTTP {}. Confira autorização e permissões.",res.status().as_u16()))}
 Ok(())
}
/// Resolve o ID numérico de um canal Twitch pelo login, usando a conta do bot.
/// É o que permite usar o bot em um canal de terceiros apenas pelo nome.
pub async fn resolve_channel(client:&reqwest::Client,p:&Profile,token:&str)->Result<String,String>{
 let login=p.channel.trim().trim_start_matches('@');
 if login.is_empty(){return Err("Digite o nome do canal da Twitch".into())}
 if !crate::twitch_ops::login_chars(login){return Err("Nome de canal inválido: use letras, números, _ ou -".into())}
 let res=crate::helix::get(client,p,token,"users",&[("login",login)]).send().await.map_err(|_|"Não foi possível consultar o canal na Twitch")?;
 if !res.status().is_success(){return Err(format!("A Twitch recusou a consulta do canal (HTTP {})",res.status().as_u16()))}
 let v:Value=res.json().await.map_err(|_|"Resposta da Twitch inválida")?;
 v["data"][0]["id"].as_str().filter(|s|!s.is_empty()).map(str::to_owned).ok_or_else(||format!("Canal @{login} não encontrado na Twitch"))
}
pub async fn twitch(rt:Arc<Runtime>,p:Profile)->Result<(),String>{
 tokio::select!{result=twitch_events(rt.clone(),p.clone())=>result,_=crate::presence::run(rt,p)=>Ok(())}
}
async fn twitch_events(rt:Arc<Runtime>,p:Profile)->Result<(),String>{
 // Os emotes da IA entram junto da conexão: a busca não atrasa o chat nem cada resposta.
 {let rt=rt.clone();let p=p.clone();tokio::spawn(async move{crate::emotes::refresh(&rt,&p).await});}
 // Sessões independentes: a queda de uma não derruba a outra no mesmo instante,
 // o que abria janelas cegas onde mensagens do chat se perdiam em silêncio.
 if crate::secrets::get(&p.id,"channel_token").is_ok() {
  // Keep both futures owned by this connection: dropping it cancels both
  // sessions instead of detaching spawned tasks after Disconnect.
  tokio::join!(session_forever(rt.clone(),p.clone(),"bot"),session_forever(rt.clone(),p.clone(),"channel"));Ok(())
 }else{session_forever(rt,p,"bot").await;Ok(())}
}
/// Mantém uma sessão EventSub de pé sozinha, com espera crescente entre tentativas.
async fn session_forever(rt:Arc<Runtime>,p:Profile,account:&'static str){
 let mut delay=2;
 loop{
  if let Err(e)=twitch_session(rt.clone(),p.clone(),account).await{rt.log(&p.id,"connection",&format!("{account}: {e}"),"error");}
  if account=="bot"{rt.status(&p.id,"reconnecting");}else{rt.dashboard.subscriptions.lock().unwrap().insert(p.id.clone(),json!({"state":"unavailable","at":crate::dashboard::now()}));}
  tokio::time::sleep(Duration::from_secs(delay)).await;delay=(delay*2).min(60);
 }
}
/// Lê a categoria atual para o estado da live. Qualquer falha é silenciosa: é só um começo.
async fn seed_category(rt:&Arc<Runtime>,p:&Profile){
 let Ok(token)=oauth::token(&rt.http,p,"channel").await else {return};
 let res=crate::helix::get(&rt.http,p,&token,"streams",&[("user_id",p.channel_id.as_str())]).send().await;
 let Ok(res)=res else {return};
 if !res.status().is_success(){return;}
 let Ok(v)=res.json::<Value>().await else {return};
 let Some(game)=v["data"][0]["game_name"].as_str() else {return};
 if !game.is_empty(){rt.live.set_category(&p.id,game);rt.log(&p.id,"live",&format!("Categoria atual: {game}"),"info");}
}
/// Assinatura por canal: inclui recompensas criadas depois da conexão.
fn channel_subscriptions(p:&Profile)->[(&'static str,&'static str,Value);10]{
 [
 ("channel.follow","2",json!({"broadcaster_user_id":p.channel_id,"moderator_user_id":p.channel_id})),
 ("channel.subscribe","1",json!({"broadcaster_user_id":p.channel_id})),
 ("channel.subscription.message","1",json!({"broadcaster_user_id":p.channel_id})),
 ("channel.subscription.gift","1",json!({"broadcaster_user_id":p.channel_id})),
 ("channel.cheer","1",json!({"broadcaster_user_id":p.channel_id})),
 ("channel.raid","1",json!({"to_broadcaster_user_id":p.channel_id})),
 ("channel.channel_points_custom_reward_redemption.add","1",json!({"broadcaster_user_id":p.channel_id})),
 ("channel.update","2",json!({"broadcaster_user_id":p.channel_id})),
 ("stream.online","1",json!({"broadcaster_user_id":p.channel_id})),
 ("stream.offline","1",json!({"broadcaster_user_id":p.channel_id}))

 ]
}
async fn twitch_session(rt:Arc<Runtime>,p:Profile,account:&str)->Result<(),String>{
 if p.channel_id.is_empty()||p.bot_id.is_empty(){return Err("Autorize as contas do canal e do bot antes de conectar".into())}
 let bot=oauth::token(&rt.http,&p,account).await?;
 let (mut ws,_)=connect_async("wss://eventsub.wss.twitch.tv/ws?keepalive_timeout_seconds=30").await.map_err(|_|"Não foi possível conectar ao EventSub")?;
 loop{
 let msg=tokio::time::timeout(Duration::from_secs(90),ws.next()).await.map_err(|_|"Twitch sem resposta; reconectando")?.ok_or("Conexão Twitch encerrada")?.map_err(|_|"Conexão Twitch interrompida")?;
 match msg{
 Message::Ping(v)=>{ws.send(Message::Pong(v)).await.map_err(|_|"Falha de conexão")?;continue},
 Message::Close(_)=>return Err("Conexão Twitch encerrada".into()),
 Message::Text(text)=>{
 let v:Value=serde_json::from_str(&text).map_err(|_|"Evento Twitch inválido")?;
 match v["metadata"]["message_type"].as_str().unwrap_or(""){
 "session_welcome"=>{
 let session=v["payload"]["session"]["id"].as_str().ok_or("Sessão Twitch inválida")?;
 if account=="bot" {
  subscribe(&rt,&p,&bot,session,"channel.chat.message","1",json!({"broadcaster_user_id":p.channel_id,"user_id":p.bot_id})).await?;
  // Deleções sincronizam o chat do overlay com a moderação; os escopos do bot
  // (user:read:chat) já cobrem esses eventos. Falha em um deles não derruba o chat.
  for kind in ["channel.chat.message_delete","channel.chat.clear","channel.chat.clear_user_messages"]{
   if let Err(err)=subscribe(&rt,&p,&bot,session,kind,"1",json!({"broadcaster_user_id":p.channel_id,"user_id":p.bot_id})).await{rt.log(&p.id,"subscription",&format!("{kind}: {err}"),"error");}
  }
  rt.status(&p.id,"online");seed_category(&rt,&p).await;
 }
 if account=="channel"{let channel=bot.clone();let mut registered=0;let mut failed=0;let mut redemption_ready=false;
 for (kind,version,condition) in channel_subscriptions(&p) {
 if let Err(err)=subscribe(&rt,&p,&channel,session,kind,version,condition).await{failed+=1;rt.log(&p.id,"subscription",&format!("{kind}: {err}"),"error");}else{registered+=1;if kind=="channel.channel_points_custom_reward_redemption.add"{redemption_ready=true;}}
 }
 rt.dashboard.subscriptions.lock().unwrap().insert(p.id.clone(),json!({"state":if failed==0{"fresh"}else{"partial"},"registered":registered,"failed":failed,"redemptionsReady":redemption_ready,"at":crate::dashboard::now()}));
 if !redemption_ready{return Err("Recebimento de resgates indisponível; reconectando a sessão do canal".into())}
 }
 },
 "notification"=>{
  if account=="channel"{if let Some(s)=rt.dashboard.subscriptions.lock().unwrap().get_mut(&p.id){s["lastEventAt"]=json!(crate::dashboard::now());}}
  let sub=v["metadata"]["subscription_type"].as_str().unwrap_or("").to_owned();
  if let Some(e)=normalize_twitch(&p,&v){rt.submit(e).await?;}
  else if sub=="channel.chat.message"{
   let payload=&v["payload"]["event"];
   let who=payload["chatter_user_name"].as_str().or(payload["user_name"].as_str()).unwrap_or("?");
   let what=payload["message"]["text"].as_str().unwrap_or("");
   rt.log(&p.id,"chat",&format!("Mensagem própria ignorada ({who}): {what}"),"info");
  }
 },
 "revocation"=>{
  if account=="bot"{return Err("A Twitch revogou uma assinatura da conta do bot; confira permissões".into())}
  let mut states=rt.dashboard.subscriptions.lock().unwrap();let state=states.entry(p.id.clone()).or_insert_with(||json!({"registered":0,"failed":0}));state["state"]=json!("partial");state["registered"]=json!(state["registered"].as_u64().unwrap_or(0).saturating_sub(1));state["failed"]=json!(state["failed"].as_u64().unwrap_or(0)+1);state["at"]=json!(crate::dashboard::now());drop(states);rt.log(&p.id,"subscription","Uma autorização Twitch foi revogada. Confira a conta do canal.","error");
  if v["payload"]["subscription"]["type"]=="channel.channel_points_custom_reward_redemption.add"{return Err("Assinatura de resgates revogada; confira a autorização do canal".into())}
 },
 "session_reconnect"=>{
 let target=v["payload"]["session"]["reconnect_url"].as_str().ok_or("Reconexão sem URL")?;
 let u=url::Url::parse(target).map_err(|_|"URL de reconexão inválida")?;
 if u.scheme()!="wss"||!u.host_str().is_some_and(|h|h=="eventsub.wss.twitch.tv"||h.ends_with(".twitch.tv")){return Err("Servidor de reconexão inválido".into())}
 let (mut next,_)=connect_async(target).await.map_err(|_|"Falha ao reconectar Twitch")?;
 let welcome=tokio::time::timeout(Duration::from_secs(15),next.next()).await.map_err(|_|"Reconexão excedeu o tempo")?.ok_or("Reconexão fechada")?.map_err(|_|"Falha de reconexão")?;
 if !welcome.is_text(){return Err("Reconexão sem confirmação".into())}
 let _=ws.close(None).await;ws=next;
 },
 _=>{}
 }
 },_=>{}
 }
 }
}
async fn subscribe(rt:&Runtime,p:&Profile,token:&str,session:&str,kind:&str,version:&str,condition:Value)->Result<(),String>{
 let res=crate::helix::post(&rt.http,p,token,"eventsub/subscriptions",&[]).json(&json!({"type":kind,"version":version,"condition":condition,"transport":{"method":"websocket","session_id":session}})).send().await.map_err(|_|"Falha ao assinar evento")?;
 if !res.status().is_success(){return Err(format!("HTTP {}: confira escopos e elegibilidade do canal",res.status().as_u16()))}Ok(())
}
pub fn normalize_twitch(p:&Profile,v:&Value)->Option<Event>{
 let payload=&v["payload"]["event"];
 let kind=match v["metadata"]["subscription_type"].as_str()?{
 "channel.chat.message"=>"chat","channel.chat.message_delete"=>"chat.delete","channel.chat.clear"=>"chat.clear","channel.chat.clear_user_messages"=>"chat.deleteUser","channel.follow"=>"follow","channel.subscribe"=>"subscription","channel.subscription.message"=>"resub","channel.subscription.gift"=>"gift","channel.cheer"=>"cheer","channel.raid"=>"raid","channel.channel_points_custom_reward_redemption.add"=>"redemption","channel.update"=>"category","stream.online"=>"live","stream.offline"=>"unlive",_=>return None};
 let user_id=payload["chatter_user_id"].as_str().or(payload["user_id"].as_str()).or(payload["target_user_id"].as_str()).or(payload["from_broadcaster_user_id"].as_str()).or(payload["broadcaster_user_id"].as_str()).unwrap_or("");
 let from_bot=!p.bot_id.is_empty()&&user_id==p.bot_id;
 // A conta do bot fala no chat e o dono quer ver: o que é chat segue em frente
 // (marcado como bot); o resto continua sendo ignorado como sempre.
 if kind!="category"&&from_bot&&kind!="chat"{return None}
 let mut role="everyone";
 if let Some(badges)=payload["badges"].as_array(){
 for b in badges{if b["set_id"]=="subscriber"{role="subscriber"}}
 for b in badges{if b["set_id"]=="vip"{role="vip"}}
 for b in badges{if b["set_id"]=="moderator"{role="moderator"}}
 }
 if user_id==p.channel_id{role="broadcaster"}
 // O payload do resgate traz o ID do resgate em data.id; a mensagem EventSub
 // tem o seu próprio ID em metadata.message_id (que continua sendo e.id, a
 // chave da deduplicação). Os dois viajam separados: cumprir resgate usa o do
 // payload, e responder no fio usa o da mensagem.
 let mut data=payload.clone();
 if kind=="chat"&&data.is_object(){data["replyable_message_id"]=payload["message_id"].clone();}
 if from_bot{if data.is_object(){data["bot"]=true.into()}}
 // `event.message_id` é o ID da mensagem de chat (usado no fio); o
 // metadata.message_id identifica a notificação e fica como e.id.
 let chat_mid=payload["message_id"].as_str().or_else(||v["metadata"]["message_id"].as_str());
 if let Some(mid)=chat_mid{if data.is_object(){data["message_id"]=mid.into()}}
 Some(Event{id:v["metadata"]["message_id"].as_str()?.into(),profile_id:p.id.clone(),kind:kind.into(),user:payload["chatter_user_name"].as_str().or(payload["user_name"].as_str()).or(payload["target_user_name"].as_str()).or(payload["from_broadcaster_user_name"].as_str()).or(payload["broadcaster_user_name"].as_str()).unwrap_or("espectador").into(),user_id:user_id.into(),role:role.into(),message:payload["message"]["text"].as_str().or(payload["message"].as_str()).or(payload["message_id"].as_str()).or(payload["user_input"].as_str()).or(payload["category_name"].as_str()).unwrap_or("").into(),data,simulated:false,rehearsal:false})
}
pub async fn youtube(rt:Arc<Runtime>,p:Profile)->Result<(),String>{
 let token=oauth::token(&rt.http,&p,"bot").await?;
 // A channel profile can point to a live video ID, without requiring broadcaster ownership.
 let res=rt.http.get("https://www.googleapis.com/youtube/v3/videos").query(&[("part","liveStreamingDetails"),("id",p.channel_id.as_str())]).bearer_auth(&token).send().await.map_err(|_|"Não foi possível consultar a transmissão")?;
 if !res.status().is_success(){return Err(format!("YouTube HTTP {}",res.status().as_u16()))}
 let v:Value=res.json().await.map_err(|_|"Resposta YouTube inválida")?;
 let chat=v["items"][0]["liveStreamingDetails"]["activeLiveChatId"].as_str().ok_or("Informe o ID de um vídeo ao vivo com chat ativo")?.to_owned();
 rt.db.set_module(&p.id,"youtube_chat",&json!(chat))?;rt.status(&p.id,"online");
 let mut page=String::new();let mut first=true;
 loop {
 let res=rt.http.get("https://www.googleapis.com/youtube/v3/liveChat/messages").query(&[("liveChatId",chat.as_str()),("part","snippet,authorDetails"),("pageToken",page.as_str())]).bearer_auth(&token).send().await.map_err(|_|"Falha ao consultar o chat YouTube")?;
 if !res.status().is_success(){return Err(format!("Chat YouTube HTTP {}. Confira quota e transmissão.",res.status().as_u16()))}
 let v:Value=res.json().await.map_err(|_|"Evento YouTube inválido")?;
 if !first {if let Some(items)=v["items"].as_array(){for item in items{
 let author=&item["authorDetails"];let snippet=&item["snippet"];
 let uid=author["channelId"].as_str().unwrap_or("");
 let kind=match snippet["type"].as_str().unwrap_or(""){"textMessageEvent"=>"chat","superChatEvent"|"superStickerEvent"=>"cheer","newSponsorEvent"|"memberMilestoneChatEvent"=>"subscription",_=>continue};
 // O chat do canal (inclusive o escrito pela conta do bot) aparece no overlay;
 // o resto da conta do bot continua sendo ignorado.
 if uid==p.bot_id&&kind!="chat"{continue}
 rt.submit(Event{id:item["id"].as_str().unwrap_or("").into(),profile_id:p.id.clone(),kind:kind.into(),user:author["displayName"].as_str().unwrap_or("espectador").into(),user_id:uid.into(),role:if author["isChatOwner"]==true{"broadcaster"}else if author["isChatModerator"]==true{"moderator"}else if author["isChatSponsor"]==true{"subscriber"}else{"everyone"}.into(),message:snippet["displayMessage"].as_str().unwrap_or("").into(),data:{let mut d=snippet.clone();if uid==p.bot_id{d["bot"]=true.into()}d},simulated:false,rehearsal:false}).await?;
 }}}
 first=false;page=v["nextPageToken"].as_str().unwrap_or("").into();
 tokio::time::sleep(Duration::from_millis(v["pollingIntervalMillis"].as_u64().unwrap_or(5000).max(1000))).await;
 }
}
#[cfg(test)] mod tests {
 use super::*;
 fn profile()->Profile {serde_json::from_value(json!({"id":"p","name":"P","platform":"twitch","channel":"thenees","channelId":"123","botId":"456"})).unwrap()}
 #[test] fn redemption_subscription_includes_future_rewards(){
  let p=profile();let specs=channel_subscriptions(&p);
  let reward=specs.iter().find(|s|s.0=="channel.channel_points_custom_reward_redemption.add").unwrap();
  assert_eq!(reward.1,"1");assert_eq!(reward.2,json!({"broadcaster_user_id":"123"}));
  assert!(reward.2.get("reward_id").is_none(),"não congelar a lista de recompensas na conexão");
 }
 #[test] fn chat_body_keeps_the_reply_thread_only_when_asked(){
  let p=profile();
  let body=chat_body(&p,"Valeu demais!",false,Some("msg-9"));
  assert_eq!(body["reply_parent_message_id"],"msg-9");
  assert_eq!(body["message"],"Valeu demais!");
  assert_eq!(body["sender_id"],"456");
  assert!(chat_body(&p,"Valeu!",false,None).get("reply_parent_message_id").is_none());
  assert!(chat_body(&p,"Valeu!",false,Some("")).get("reply_parent_message_id").is_none(),"id vazio não abre fio");
  assert_eq!(chat_body(&p,"Valeu!",true,None)["pin"],true);
 }
 #[test] fn resub_e_gift_viram_eventos_proprios() {
  let p=profile();
  let v=json!({"metadata":{"subscription_type":"channel.subscription.message","message_id":"m9"},"payload":{"event":{"user_id":"77","user_name":"Bia","broadcaster_user_id":"123","tier":"2000","cumulative_months":5,"streak_months":3,"message":{"text":"amo aqui"}}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str(),e.message.as_str()),("resub","Bia","amo aqui"));
  assert_eq!(e.data["cumulative_months"],5);
  let g=json!({"metadata":{"subscription_type":"channel.subscription.gift","message_id":"m10"},"payload":{"event":{"user_id":"78","user_name":"Clau","broadcaster_user_id":"123","tier":"1000","total":3,"is_anonymous":false}}});
  let e=normalize_twitch(&p,&g).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str()),("gift","Clau"));
  assert_eq!(e.data["total"],3);
 }
 #[test] fn stream_online_and_offline_become_live_events() {
  let p=profile();
  let v=json!({"metadata":{"subscription_type":"stream.online","message_id":"m11"},"payload":{"event":{"broadcaster_user_id":"123","broadcaster_user_login":"thenees","broadcaster_user_name":"Thenees","started_at":"2026-10-04T20:00:00Z"}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str(),e.role.as_str()),("live","Thenees","broadcaster"));
  let v=json!({"metadata":{"subscription_type":"stream.offline","message_id":"m12"},"payload":{"event":{"broadcaster_user_id":"123","broadcaster_user_login":"thenees","broadcaster_user_name":"Thenees"}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str()),("unlive","Thenees"));
 }
 #[test] fn cheer_raid_follow_and_sub_carry_their_data() {
  let p=profile();
  let v=json!({"metadata":{"subscription_type":"channel.cheer","message_id":"m20"},"payload":{"event":{"user_id":"77","user_name":"Ana","broadcaster_user_id":"123","bits":500,"message":{"text":"toma"}}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str()),("cheer","Ana"));
  assert_eq!(e.data["bits"],500);
  let v=json!({"metadata":{"subscription_type":"channel.raid","message_id":"m21"},"payload":{"event":{"from_broadcaster_user_id":"78","from_broadcaster_user_name":"RaidMan","broadcaster_user_id":"123","viewers":42}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str()),("raid","RaidMan"));
  assert_eq!(e.data["viewers"],42);
  let v=json!({"metadata":{"subscription_type":"channel.follow","message_id":"m22"},"payload":{"event":{"user_id":"79","user_name":"Seguidor","broadcaster_user_id":"123"}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str()),("follow","Seguidor"));
  let v=json!({"metadata":{"subscription_type":"channel.subscribe","message_id":"m23"},"payload":{"event":{"user_id":"80","user_name":"Subzado","broadcaster_user_id":"123","tier":"2000","is_gift":false}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.user.as_str()),("subscription","Subzado"));
  assert_eq!(e.data["tier"],"2000");
 }
 #[test] fn chat_reply_uses_the_chat_message_id_not_the_notification_id() {
 let p=profile();
 let v=json!({"metadata":{"subscription_type":"channel.chat.message","message_id":"notification-id"},"payload":{"event":{"chatter_user_id":"77","chatter_user_name":"Ana","message_id":"chat-id","message":{"text":"cleitin"}}}});
 let e=normalize_twitch(&p,&v).unwrap();
 assert_eq!(e.id,"notification-id","deduplicação usa a notificação");
 assert_eq!(e.data["message_id"],"chat-id","o fio usa o ID da mensagem de chat");
 assert_eq!(e.data["replyable_message_id"],"chat-id");
}
#[test] fn channel_update_tells_the_live_state_which_category_is_on() {
  let p=profile();
  let v=json!({"metadata":{"subscription_type":"channel.update","message_id":"m1"},"payload":{"event":{"broadcaster_user_id":"123","broadcaster_user_name":"Thenees","title":"Ranked","category_name":"Counter-Strike 2"}}});
  let e=normalize_twitch(&p,&v).unwrap();
  assert_eq!((e.kind.as_str(),e.message.as_str(),e.user.as_str(),e.role.as_str()),("category","Counter-Strike 2","Thenees","broadcaster"));
  assert_eq!(e.data["category_name"],"Counter-Strike 2");
  // O canal pode trocar de jogo mesmo quando o bot é a própria conta.
  let own=json!({"metadata":{"subscription_type":"channel.update","message_id":"m2"},"payload":{"event":{"broadcaster_user_id":"456","broadcaster_user_name":"Streamer","category_name":"Just Chatting"}}});
  assert_eq!(normalize_twitch(&p,&own).map(|e|e.kind),Some("category".into()));
  // A fala da conta do bot aparece no chat do overlay (o dono quer ver o que o
  // bot fala), marcada como bot — as automações seguem ignorando.
  let chat=json!({"metadata":{"subscription_type":"channel.chat.message","message_id":"m3"},"payload":{"event":{"chatter_user_id":"456","chatter_user_name":"botinhos","message":{"text":"oi"}}}});
  let said=normalize_twitch(&p,&chat).expect("a fala do bot chega ao chat do overlay");
  assert_eq!(said.kind,"chat");
  assert_eq!(said.data["bot"],true,"marcada como bot para o overlay e para os filtros");
  assert_eq!(said.data["message_id"],"m3","sem event.message_id, usa o da notificação");
  assert!(said.data["replyable_message_id"].is_null(),"sem ID real não pode ser destino de pedido direcionado");
 }
}
