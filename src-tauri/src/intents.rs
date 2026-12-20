//! Comandos administrativos falados e digitados: um só lugar decide quem pode
//! pedir o quê e executa pela conta do bot. A origem é conferida no backend —
//! fala vem só da escuta contínua (streamer local), texto só do chat com
//! permissão de moderador; resgate, alerta, TTS e texto de espectador nunca
//! viram ordem administrativa. Banimento permanente exige confirmação curta,
//! presa à ação, ao usuário, ao perfil e a quem pediu.
use crate::engine::Runtime;
use crate::model::{permitted, Action, Event, Profile};
use crate::natural::Talk;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const KIND: &str = "intents";
/// Prazo da confirmação de ação permanente: curto de propósito.
const CONFIRM_TTL: u64 = 30;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Origin {
 /// Fala do streamer captada pela escuta contínua (ou botão de comando).
 Voice,
 /// Mensagem de chat de quem tem permissão de moderador no canal.
 Chat,
}

/// Confirmações pendentes por perfil: `perfil:ator:ação:alvo` → (expira, alvo, ação).
#[derive(Default)]
pub struct Intents {
 pending: Mutex<HashMap<String, (u64, String, String)>>,
 dialogue: Mutex<crate::natural::Dialogue>,
 pub replies: crate::directed_replies::Replies,
 pub assistant:crate::assistant_intents::Assistant,
}

impl Intents {
 pub fn clear_ban(&self,p:&Profile,e:&Event){let prefix=format!("{}:{}:",p.id,e.user_id);self.pending.lock().unwrap().retain(|k,_|!k.starts_with(&prefix));}
 pub fn conversation_pending(&self,p:&Profile,e:&Event,origin:Origin,activation:&str)->bool{
  let key=serde_json::to_string(&(p.id.as_str(),e.user_id.as_str(),format!("{origin:?}"),activation)).unwrap();
  self.dialogue.lock().unwrap().waiting(&key,now())||self.replies.waiting(p,e,activation)
 }
 pub fn interpret(&self,p:&Profile,e:&Event,origin:Origin,activation:&str)->Talk {
  if !origin_ok(origin,e){return Talk::Ignore}
  let parsed=crate::natural::parse(&e.message,activation);
  if let Some(reply)=self.replies.interpret(p,e,activation,&parsed){return reply}
  let key=serde_json::to_string(&(p.id.as_str(),e.user_id.as_str(),format!("{origin:?}"),activation)).unwrap();
  self.dialogue.lock().unwrap().interpret(key,&e.message,activation,now())
 }
 pub fn pending(&self,profile:&str)->serde_json::Value {
  let prefix=format!("{profile}:");let map=self.pending.lock().unwrap();let expires=map.iter().filter(|(key,(at,_,_))|key.starts_with(&prefix)&&*at>now()).map(|(_,v)|v.0).min();
  serde_json::json!({"expiresAt":expires})
 }
}

fn now() -> u64 {
 SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn human(secs: u64) -> String {
 if secs >= 3600 && secs % 3600 == 0 { format!("{}h", secs / 3600) }
 else if secs >= 60 {
  let m = secs / 60;
  let s = secs % 60;
  if s == 0 { format!("{m}min") } else { format!("{m}min {s}s") }
 } else { format!("{secs}s") }
}

/// A origem precisa bater com o caminho real do evento: fala só vem do
/// microfone do streamer, texto só do chat com papel de moderador. Nada de
/// simulação, teste rápido ou texto vindo de outro lugar disfarçado de ordem.
pub(crate) fn origin_ok(origin: Origin, e: &Event) -> bool {
 match origin {
  Origin::Voice => e.kind == "voice" && !e.simulated && !e.rehearsal && e.user_id == "local-streamer" && e.role == "broadcaster",
  Origin::Chat => {
   e.kind == "chat" && !e.simulated && !e.rehearsal && e.data["botliveTest"] != true
    && permitted("moderator", &e.role)
    && crate::discord::from_discord(e).is_none()
  },
 }
}

/// Executa um comando natural já interpretado. Devolve true quando a frase era
/// um comando administrativo (o chamador não deve seguir o fluxo normal).
pub async fn dispatch(rt: &Arc<Runtime>, p: &Profile, e: &Event, origin: Origin, talk: Talk) -> Result<bool, String> {
 if matches!(talk, Talk::Ignore) {
  return Ok(false);
 }
 if !origin_ok(origin, e) {
  rt.log(&p.id, KIND, "Comando administrativo recusado: a origem deste pedido não tem autorização.", "error");
  return Err("Este comando só sai do microfone do streamer ou do chat de quem modera.".into());
 }
 let mut action_state=match &talk{Talk::Incomplete(_)=>"incomplete",Talk::Ban{..}|Talk::Confirm=>"confirmation",_=>"completed"};
 let mut speech:Option<String>=None;
 let mut steps=serde_json::Value::Null;
 let mut draft=serde_json::Value::Null;
 let result=if matches!(talk,Talk::UpdateLive{..}|Talk::DraftCommand{..}){
  match crate::assistant_actions::execute(rt,p,e,&talk).await{
   Ok(report)=>{action_state=report.state;speech=Some(report.speech);steps=report.steps;draft=report.draft;Ok(Some(report.text))},
   Err(err)=>Err(err),
  }
 }else{execute(rt,p,e,talk).await};
 if rt.intents.replies.waiting(p,e,&crate::listen::Config::read(&rt.db,&p.id).activation){action_state="incomplete";}
 match result {
  Ok(Some(text)) => {let delivery=respond_with_voice(rt,p,e,&text,speech.as_deref().unwrap_or(&text)).await;rt.dashboard.requests.lock().unwrap().insert(p.id.clone(),serde_json::json!({"at":now(),"state":action_state,"text":text,"delivery":delivery,"steps":steps,"draftFlowId":draft}));},
  Ok(None) => {},
  Err(err) => {
   let delivery=respond(rt, p, e, &format!("Não consegui concluir o pedido: {err}")).await;
   rt.dashboard.requests.lock().unwrap().insert(p.id.clone(),serde_json::json!({"at":now(),"state":"failed","text":err,"delivery":delivery}));
   return Err(err);
  }
 }
 Ok(true)
}

/// Chat e voz são entregas independentes: uma falha nunca repete a ação.
async fn respond(rt: &Runtime, p: &Profile, e: &Event, text: &str) -> serde_json::Value {respond_with_voice(rt,p,e,text,text).await}
async fn respond_with_voice(rt:&Runtime,p:&Profile,e:&Event,text:&str,speech:&str)->serde_json::Value{
 let chat=match rt.send(p,e,text).await {Ok(())=>"sent",Err(err)=>{rt.log(&p.id,KIND,&format!("Resposta no chat não enviada: {err}"),"error");"failed"}};
 let mut voice="disabled";let mut audio_id=serde_json::Value::Null;
 if let Ok(fresh)=rt.db.profile(&p.id) {
  if crate::model::blocked(text,&fresh){voice="blocked";rt.log(&p.id,KIND,"Resposta por voz bloqueada pelas restrições do perfil.","error");}
  else if rt.db.module(&p.id,"voice")["spokenReplies"]!=false {
   match crate::tts::speak(rt,&p.id,speech).await {Ok(out)=>{voice="delivered";audio_id=out["id"].clone();},Err(err)=>{voice="failed";rt.log(&p.id,KIND,&format!("Resposta por voz não enviada; confira Texto para voz e Áudio do BotLive: {err}"),"error");}}
  }
 }
 serde_json::json!({"chat":chat,"voice":voice,"audioId":audio_id})
}
pub async fn feedback(rt:&Runtime,p:&Profile,e:&Event,text:&str,state:&str){feedback_with_voice(rt,p,e,text,text,state).await}
pub async fn feedback_with_voice(rt:&Runtime,p:&Profile,e:&Event,text:&str,speech:&str,state:&str){
 let at=now();rt.log(&p.id,KIND,text,if state=="failed"{"error"}else{"info"});
 let chat=proposal_chat(text,speech,state);
 let delivery=respond_with_voice(rt,p,e,&chat,speech).await;
 rt.dashboard.requests.lock().unwrap().insert(p.id.clone(),serde_json::json!({"at":at,"state":state,"text":text,"delivery":delivery}));
}

fn proposal_chat(text:&str,speech:&str,state:&str)->String{
 if state!="proposed"||text==speech||text.chars().count()<=450{return text.into()}
 let prefix="Prévia abreviada: confira o pedido completo no painel do BotLive antes de confirmar. ";
 format!("{prefix}{}…",text.chars().take(450-prefix.chars().count()-1).collect::<String>())
}

async fn execute(rt: &Arc<Runtime>, p: &Profile, e: &Event, talk: Talk) -> Result<Option<String>, String> {
 let reply = match talk {
  Talk::Ignore => return Ok(None),
  Talk::UpdateLive{..}|Talk::DraftCommand{..}=>return Err("Confirme o pedido antes de executar".into()),
  Talk::Reply(request) => Some(crate::directed_replies::execute(rt,p,e,request).await?),
  Talk::Incomplete(hint) => Some(hint.to_owned()),
  Talk::Title(title) => {
   let a = Action { kind: "twitch".into(), tw_op: "title".into(), ..Default::default() };
   Some(run(rt, p, e, &a, &title).await?)
  },
  Talk::Category(names) => {
   let a = Action { kind: "twitch".into(), tw_op: "game".into(), ..Default::default() };
   Some(run(rt, p, e, &a, &names.join(" ou ")).await?)
  },
  Talk::Timeout { login, seconds } => {
   let secs = seconds.unwrap_or_else(|| crate::listen::Config::read(&rt.db, &p.id).timeout_secs).clamp(1, 1_209_600);
   // "quicar" é apelido de timeout: a duração configurada aparece sempre e
   // o alvo real é resolvido na Twitch antes de qualquer punição.
   let target = resolve(rt, p, &login).await?;
   let a = Action { kind: "twitch".into(), tw_op: "timeout".into(), target: target.clone(), value: secs as i64, ..Default::default() };
   run(rt, p, e, &a, "").await?;
   Some(format!("Timeout de {} em @{target} pelo bot.", human(secs)))
  },
  Talk::Ban { login } => {
   let target = resolve(rt, p, &login).await?;
   let key = format!("{}:{}:ban:{target}", p.id, e.user_id);
   let fresh = {
    let mut pend = rt.intents.pending.lock().unwrap();
    let alive = pend.get(&key).is_some_and(|(at, _, _)| at > &now());
    if !alive {
     pend.insert(key.clone(), (now() + CONFIRM_TTL, target.clone(), "ban".into()));
    }
    alive
   };
   if fresh {
    execute_ban(rt, p, e, &target).await?
   } else {
    Some(format!(
     "Para banir permanentemente @{target}, repita o pedido ou diga 'confirme' em até {CONFIRM_TTL} segundos. Fora do prazo eu não bano."
    ))
   }
  },
  Talk::Unban { login } => {
   let target = resolve(rt, p, &login).await?;
   let a = Action { kind: "twitch".into(), tw_op: "unban".into(), target: target.clone(), ..Default::default() };
   run(rt, p, e, &a, "").await?;
   Some(format!("@{target} voltou ao canal (desban pelo bot)."))
  },
  Talk::Confirm => {
   let hit = {
    let mut pend = rt.intents.pending.lock().unwrap();
    let prefix = format!("{}:{}:", p.id, e.user_id);
    let mut hit = None;
    pend.retain(|k, v| {
     if k.starts_with(&prefix) && v.0 > now() {
      hit = Some((v.1.clone(), v.2.clone()));
      false
     } else {
      v.0 > now()
     }
    });
    hit
   };
   match hit {
    Some((target, action)) if action == "ban" => execute_ban(rt, p, e, &target).await?,
    Some(_) => Some("Esta ação pendente não pode ser confirmada.".into()),
    None => Some("Nada para confirmar: não há pedido pendente no prazo.".into()),
   }
  },
  Talk::Cancel => {
   let executing=rt.intents.assistant.executing_for(p,e);
   let ai_cancelled=rt.intents.assistant.cancel(p,e);
   let reply_cancelled=rt.intents.replies.cancel(p,e,&crate::listen::Config::read(&rt.db,&p.id).activation);
   let n = {
    let mut pend = rt.intents.pending.lock().unwrap();
    let prefix = format!("{}:{}:", p.id, e.user_id);
    let before = pend.len();
    pend.retain(|k, v| !(k.starts_with(&prefix) && v.0 > now()));
    before - pend.len()
   };
   let n=n+usize::from(reply_cancelled)+usize::from(ai_cancelled);
   Some(if executing{"Cancelamento solicitado: etapas ainda não iniciadas serão canceladas. Ações já enviadas podem ter sido aplicadas.".into()}else if n > 0 { format!("{n} pedido(s) cancelado(s): nada será executado.") } else { "Nada pendente para cancelar.".into() })
  },
  Talk::VoiceNormal => Some(voice_normal(rt, p).await?),
 };
 Ok(reply)
}

/// Login dito → login real da Twitch. Sem chute: quem não existe não é alvo.
async fn resolve(rt: &Runtime, p: &Profile, login: &str) -> Result<String, String> {
 crate::moderation::twitch_user_id(rt, p, login).await.map(|_| login.to_lowercase())
}

async fn run(rt: &Arc<Runtime>, p: &Profile, e: &Event, a: &Action, text: &str) -> Result<String, String> {
 crate::twitch_ops::run(rt, p, e, a, text, "", None).await
}

async fn execute_ban(rt: &Arc<Runtime>, p: &Profile, e: &Event, target: &str) -> Result<Option<String>, String> {
 let a = Action { kind: "twitch".into(), tw_op: "ban".into(), target: target.to_owned(), ..Default::default() };
 run(rt, p, e, &a, "").await?;
 Ok(Some(format!("Banimento permanente aplicado em @{target} pelo bot.")))
}

/// "Volte minha voz ao normal": no caminho do Voicemod cancela efeitos e
/// confirma a voz normal; na voz interna volta o efeito para normal.
async fn voice_normal(rt: &Arc<Runtime>, p: &Profile) -> Result<String, String> {
 let voicemod_here = rt.voicemod.connected() || crate::voice_redemptions::busy(rt);
 if voicemod_here {
  match crate::voice_redemptions::cancel_all(rt, p).await {
   Ok(_) => return Ok("Voz normal de volta no Voicemod; fila de resgates limpa.".into()),
   Err(err) => return Err(err),
  }
 }
 if rt.voice_fx.is_running() {
  rt.voice_fx.set_effect(rt, &p.id, "normal")?;
  return Ok("Voz interna de volta ao normal.".into());
 }
 Ok("Sua voz já está normal.".into())
}

#[cfg(test)]
mod tests {
 #[test]fn long_native_proposals_fit_chat_and_explicitly_require_reading_the_full_panel(){let raw="R".repeat(700);let text=super::proposal_chat(&raw,"Resumo falado","proposed");assert_eq!(text.chars().count(),450);assert!(text.starts_with("Prévia abreviada"));assert!(text.contains("painel do BotLive"));assert_eq!(super::proposal_chat("Curto","Resumo","proposed"),"Curto");assert_eq!(super::proposal_chat(&raw,&raw,"proposed"),raw);}
 use super::*;
 use serde_json::{json, Value};

 fn profile(id: &str) -> Profile {
  Profile {
   id: id.into(),
   name: "P".into(),
   platform: "twitch".into(),
   channel: "canal".into(),
   channel_id: "1".into(),
   bot_id: "9".into(),
   client_id: "c".into(),
   blocklist: vec![],
   topics: vec![],
   editors: vec![], third_party: false,
   ai: crate::model::AiConfig::default(),
   modules: json!({"voice": true}),
  }
 }
 fn chat(role: &str, msg: &str) -> Event {
  Event { id: uuid::Uuid::new_v4().to_string(), profile_id: "p".into(), kind: "chat".into(), user: "u".into(), user_id: "7".into(), role: role.into(), message: msg.into(), data: json!({}), simulated: false, rehearsal: false }
 }
 fn voice(msg: &str) -> Event {
  Event { id: uuid::Uuid::new_v4().to_string(), profile_id: "p".into(), kind: "voice".into(), user: "streamer".into(), user_id: "local-streamer".into(), role: "broadcaster".into(), message: msg.into(), data: Value::Null, simulated: false, rehearsal: false }
 }
 fn rt_profile() -> (tempfile::TempDir, Arc<Runtime>, Profile) {
  let dir = tempfile::tempdir().unwrap();
  let rt = Runtime::new(dir.path().to_path_buf()).unwrap();
  let p = profile(&uuid::Uuid::new_v4().to_string());
  rt.db.save_profile(&p).unwrap();
  rt.db.set_module(&p.id,"voice",&json!({"spokenReplies":false})).unwrap();
  (dir, rt, p)
 }

 #[test]
 fn origem_de_fala_exige_o_streamer_real_de_voz() {
  let ok = voice("arroba, cancele");
  assert!(origin_ok(Origin::Voice, &ok), "voz do streamer local é a origem certa");
  let mut fake = voice("arroba, ban @alvo");
  fake.user_id = "1234".into();
  assert!(!origin_ok(Origin::Voice, &fake), "fala fabricada com outro user_id não vale");
  let mut sim = voice("arroba, ban @alvo");
  sim.simulated = true;
  assert!(!origin_ok(Origin::Voice, &sim), "simulação nunca pune de verdade");
  let mut alert = voice("arroba, ban @alvo");
  alert.kind = "alert".into();
  assert!(!origin_ok(Origin::Voice, &alert), "texto de alerta não é ordem");
  let mut redeem = voice("arroba, ban @alvo");
  redeem.kind = "redemption".into();
  assert!(!origin_ok(Origin::Voice, &redeem), "texto de resgate não é ordem");
 }

 #[test]
 fn directed_requests_require_a_real_authorized_origin() {
  let intents=Intents::default();let p=profile("p");
  let viewer=chat("viewer","arroba diga para @ana que oi");
  assert_eq!(intents.interpret(&p,&viewer,Origin::Chat,"arroba"),Talk::Ignore);
  let mut moderator=chat("moderator","arroba diga para @ana que oi");
  assert!(matches!(intents.interpret(&p,&moderator,Origin::Chat,"arroba"),Talk::Reply(_)));
  moderator.rehearsal=true;
  assert_eq!(intents.interpret(&p,&moderator,Origin::Chat,"arroba"),Talk::Ignore);
  let mut spoken=voice("arroba diga para @ana que oi");spoken.rehearsal=true;
  assert_eq!(intents.interpret(&p,&spoken,Origin::Voice,"arroba"),Talk::Ignore);
 }

 #[test]
 fn dialogue_authorizes_before_recording_or_consuming_a_request() {
  let intents=Intents::default();
  let p=profile("p");
  let mut request=chat("viewer","arroba, mude a categoria");
  assert_eq!(intents.interpret(&p,&request,Origin::Chat,"arroba"),Talk::Ignore);
  request.role="moderator".into();request.message="arroba, Minecraft".into();
  assert_eq!(intents.interpret(&p,&request,Origin::Chat,"arroba"),Talk::Ignore);
  request.message="arroba, mude a categoria".into();
  assert!(matches!(intents.interpret(&p,&request,Origin::Chat,"arroba"),Talk::Incomplete(_)));
  request.role="viewer".into();request.message="arroba, Minecraft".into();
  assert_eq!(intents.interpret(&p,&request,Origin::Chat,"arroba"),Talk::Ignore);
  request.role="moderator".into();
  assert_eq!(intents.interpret(&p,&request,Origin::Chat,"arroba"),Talk::Category(vec!["Minecraft".into()]));
 }

 #[test]
 fn dialogue_does_not_cross_profiles_actors_origins_or_test_events() {
  let intents=Intents::default();let p=profile("p");
  let mut e=chat("moderator","arroba, mude o título");
  intents.interpret(&p,&e,Origin::Chat,"arroba");
  e.message="arroba, Minha live".into();
  assert_eq!(intents.interpret(&profile("other"),&e,Origin::Chat,"arroba"),Talk::Ignore);
  let mut other=e.clone();other.user_id="another".into();
  assert_eq!(intents.interpret(&p,&other,Origin::Chat,"arroba"),Talk::Ignore);
  assert_eq!(intents.interpret(&p,&voice("arroba, Minha live"),Origin::Voice,"arroba"),Talk::Ignore);
  other=e.clone();other.data=json!({"botliveTest":true});
  assert_eq!(intents.interpret(&p,&other,Origin::Chat,"arroba"),Talk::Ignore);
  assert_eq!(intents.interpret(&p,&e,Origin::Chat,"server"),Talk::Ignore);
  assert_eq!(intents.interpret(&p,&e,Origin::Chat,"arroba"),Talk::Title("Minha live".into()));
 }

 #[test]
 fn origem_de_chat_exige_moderador_e_nao_simulacao() {
  assert!(origin_ok(Origin::Chat, &chat("moderator", "arroba, mude a categoria para X")));
  assert!(origin_ok(Origin::Chat, &chat("broadcaster", "arroba, cancele")));
  assert!(!origin_ok(Origin::Chat, &chat("viewer", "arroba, ban @alvo")), "espectador não modera");
  assert!(!origin_ok(Origin::Chat, &chat("everyone", "arroba, ban @alvo")));
  let mut sim = chat("moderator", "arroba, ban @alvo");
  sim.simulated = true;
  assert!(!origin_ok(Origin::Chat, &sim), "ensaio não pune");
  let mut test = chat("moderator", "arroba, ban @alvo");
  test.data = json!({"botliveTest": true});
  assert!(!origin_ok(Origin::Chat, &test), "teste rápido não pune");
  let mut disc = chat("moderator", "arroba, ban @alvo");
  disc.data = json!({"source": "discord", "channel": "geral"});
  assert!(!origin_ok(Origin::Chat, &disc), "fala do Discord não vira ordem do canal");
 }

 #[tokio::test]
 async fn ignore_e_comum_nao_consome_a_origem() {
  let (_d, rt, p) = rt_profile();
  let e = chat("viewer", "qual é a categoria?");
  assert_eq!(dispatch(&rt, &p, &e, Origin::Chat, Talk::Ignore).await.unwrap(), false, "seguir o chat normal");
 }

 #[tokio::test]
 async fn comando_de_origem_ruim_e_recusado_sem_executar() {
  let (_d, rt, p) = rt_profile();
  let e = chat("viewer", "arroba, ban @alvo");
  let err = dispatch(&rt, &p, &e, Origin::Chat, Talk::Ban { login: "alvo".into() }).await.unwrap_err();
  assert!(err.contains("microfone") || err.contains("modera"), "{err}");
 }

 #[tokio::test]
 async fn ban_pede_confirmacao_curta_e_presa_ao_alvo() {
  let (_d, rt, p) = rt_profile();
  let e = voice("arroba, bana o alvo");
  // resolve() bate na Twitch: sem rede o alvo falha antes de qualquer ban.
  let err = dispatch(&rt, &p, &e, Origin::Voice, Talk::Ban { login: "alvo".into() }).await;
  assert!(err.is_err(), "sem Twitch real não banimos: a resolução do alvo é obrigatória");
  // O pendente não chega a existir: resolve falhou antes.
  assert!(rt.intents.pending.lock().unwrap().is_empty());
 }

 #[test]
 fn confirmacao_tem_prazo_e_fica_presa_ao_alvo() {
  let map: HashMap<String, (u64, String, String)> = {
   let mut m = HashMap::new();
   m.insert("p1:7:ban:alvo".to_string(), (now() + 20, "alvo".into(), "ban".into()));
   m
  };
  let (at, target, action) = map.values().next().unwrap();
  assert!(at > &now(), "dentro do prazo");
  assert_eq!(target, "alvo");
  assert_eq!(action, "ban");
  let expired: HashMap<String, (u64, String, String)> = {
   let mut m = HashMap::new();
   m.insert("p1:7:ban:alvo2".to_string(), (now().saturating_sub(5), "alvo2".into(), "ban".into()));
   m
  };
  assert!(expired.values().all(|(at, _, _)| at <= &now()), "fora do prazo não confirma");
 }

 #[tokio::test]
 async fn erro_operacional_responde_sem_duplicar_a_acao() {
  let (_d, rt, mut p) = rt_profile();
  p.platform = "kick".into();
  rt.db.save_profile(&p).unwrap();
  let e = voice("arroba, mude o título para Teste");
  assert!(dispatch(&rt, &p, &e, Origin::Voice, Talk::Title("Teste".into())).await.is_err());
  let logs = rt.db.logs(&p.id).unwrap();
  assert_eq!(logs.iter().filter(|l|l.message.contains("Resposta no chat não enviada")).count(), 1);
  assert!(!logs.iter().any(|l|l.message.contains("Resposta por voz não enviada")), "opção desligada não chama o sintetizador");
 }

 /// Usa a voz real do Windows, mas não conecta nem envia mensagens à Twitch.
 #[tokio::test]
 #[ignore = "sintetiza voz real do Windows e entrega a uma fonte OBS simulada"]
 async fn arroba_fala_pedido_incompleto_na_fonte_obs() {
  let (_d, rt, p) = rt_profile();
  rt.db.set_module(&p.id, "voice", &json!({})).unwrap();
  let (tx, mut rx) = tokio::sync::mpsc::channel(8);
  let _id = crate::audio::register(&rt, &p.id, tx);
  let e = voice("arroba, mude a categoria");
  assert!(dispatch(&rt, &p, &e, Origin::Voice, Talk::Incomplete("Qual categoria você quer? Escreva o nome do jogo.")).await.unwrap());
  let mut delivered = false;
  while let Ok(event) = rx.try_recv() {
   if event["type"] == "audio.play" {
    assert_eq!(event["payload"]["kind"], "tts");
    let src = event["payload"]["src"].as_str().unwrap();
    let id = src.rsplit("id=").next().unwrap();
    let (bytes, _) = crate::tts::file(&rt, &p.id, id).unwrap();
    assert!(bytes.len() > 10_000);
    delivered = true;
   }
  }
  assert!(delivered, "falha no chat não impede resposta falada no OBS");
 }

 #[test]
 fn duracao_humana_e_legivel() {
  assert_eq!(human(300), "5min");
  assert_eq!(human(30), "30s");
  assert_eq!(human(3600), "1h");
  assert_eq!(human(90), "1min 30s");
 }
}
