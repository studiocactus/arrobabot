//! Recent real Twitch messages and clarification state for directed replies.
use crate::{
    engine::Runtime,
    model::{Event, Flow, Profile},
    natural::{ReplyRequest, Talk},
};
use std::{
    collections::{HashMap, VecDeque},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

const TTL: Duration = Duration::from_secs(300);
#[derive(Clone)]
struct Message {
    at: Instant,
    channel: String,
    login: String,
    event: Event,
}
struct Pending {
    at: Instant,
    profile: String,
    request: ReplyRequest,
    choose_person: bool,
}
#[derive(Default)]
struct State {
    messages: HashMap<String, VecDeque<Message>>,
    pending: HashMap<String, Pending>,
}
#[derive(Default)]
pub struct Replies(Mutex<State>);
enum Selection {
    Found(Event),
    Clarify(String, bool),
    Missing,
}
fn fold(s: &str) -> String {
    s.trim().trim_start_matches('@').to_lowercase()
}
fn key(p: &Profile, e: &Event, activation: &str) -> String {
    serde_json::to_string(&(&p.id, &p.channel_id, &e.user_id, &e.kind, activation)).unwrap()
}
impl State {
    fn prune(&mut self) {
        self.messages.retain(|_, rows| {
            rows.retain(|m| m.at.elapsed() < TTL);
            !rows.is_empty()
        });
        self.pending
            .retain(|_, p| p.at.elapsed() < Duration::from_secs(60));
    }
    fn select(&self, p: &Profile, r: &ReplyRequest) -> Selection {
        let rows = self.messages.get(&p.id);
        let matches: Vec<&Message> = rows
            .into_iter()
            .flatten()
            .filter(|m| {
                m.channel == p.channel_id
                    && m.at.elapsed() < TTL
                    && (fold(&m.login) == fold(&r.target) || fold(&m.event.user) == fold(&r.target))
            })
            .collect();
        // A real login wins over a display-name collision.
        let exact: Vec<&Message> = matches
            .iter()
            .copied()
            .filter(|m| fold(&m.login) == fold(&r.target))
            .collect();
        let matches = if exact.is_empty() { matches } else { exact };
        if matches.is_empty() {
            return Selection::Missing;
        }
        let users: std::collections::HashSet<&str> =
            matches.iter().map(|m| m.event.user_id.as_str()).collect();
        if users.len() > 1 {
            return Selection::Clarify("Encontrei mais de uma pessoa com esse nome. Chame o assistente novamente e diga o @login exato em até 60 segundos.".into(),true);
        }
        let matches: Vec<&Message> = matches
            .into_iter()
            .filter(|m| {
                r.selector
                    .as_ref()
                    .is_none_or(|s| m.event.message.to_lowercase().contains(&s.to_lowercase()))
            })
            .collect();
        if matches.len() == 1 {
            return Selection::Found(matches[0].event.clone());
        }
        Selection::Clarify("Não consegui escolher uma única mensagem dessa pessoa. Chame o assistente novamente e diga um trecho único da mensagem em até 60 segundos, ou cancele o pedido.".into(),false)
    }
}
impl Replies {
    pub fn clear(&self, profile: &str) {
        let mut s = self.0.lock().unwrap();
        s.messages.remove(profile);
        s.pending.retain(|_, p| p.profile != profile);
    }
    pub fn observe(&self, p: &Profile, e: &Event) {
        if p.platform != "twitch"
            || e.simulated
            || e.rehearsal
            || e.data["botliveTest"] == true
            || crate::discord::from_discord(e).is_some()
            || e.data["broadcaster_user_id"] != p.channel_id
        {
            return;
        }
        let mut s = self.0.lock().unwrap();
        s.prune();
        match e.kind.as_str() {
            "chat.clear" => {
                s.messages.remove(&p.id);
            }
            "chat.delete" => {
                if let Some(rows) = s.messages.get_mut(&p.id) {
                    rows.retain(|m| m.event.data["message_id"] != e.data["message_id"]);
                }
            }
            "chat.deleteUser" => {
                if let Some(rows) = s.messages.get_mut(&p.id) {
                    rows.retain(|m| m.event.user_id != e.user_id);
                }
            }
            "chat"
                if !e.user_id.is_empty()
                    && e.user_id != p.bot_id
                    && !e.message.trim().is_empty() =>
            {
                let Some(id) = e.data["message_id"].as_str().filter(|s| !s.is_empty()) else {
                    return;
                };
                if e.data["replyable_message_id"] != id {
                    return;
                }
                // Only an actual chat payload supplies a replyable message id.
                let Some(login) = e.data["chatter_user_login"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                else {
                    return;
                };
                let rows = s.messages.entry(p.id.clone()).or_default();
                if rows.iter().any(|m| m.event.data["message_id"] == id) {
                    return;
                }
                rows.push_back(Message {
                    at: Instant::now(),
                    channel: p.channel_id.clone(),
                    login: login.into(),
                    event: e.clone(),
                });
                while rows.len() > 100 {
                    rows.pop_front();
                }
            }
            _ => {}
        }
    }
    pub fn interpret(
        &self,
        p: &Profile,
        e: &Event,
        activation: &str,
        parsed: &Talk,
    ) -> Option<Talk> {
        let mut s = self.0.lock().unwrap();
        s.prune();
        let k = key(p, e, activation);
        if !matches!(parsed, Talk::Ignore) {
            if !matches!(parsed, Talk::Cancel) {
                s.pending.remove(&k);
            }
            return None;
        }
        let body = crate::natural::addressed(&e.message, activation)?.trim();
        if body.is_empty() || body.chars().count() > 100 || body.contains(['?', ':', '"', '\'']) {
            return None;
        }
        if matches!(
            body.split_whitespace()
                .next()
                .map(str::to_lowercase)
                .as_deref(),
            Some("não" | "nao" | "nunca" | "sim" | "ok")
        ) {
            return None;
        }
        let pending = s.pending.remove(&k)?;
        let mut r = pending.request;
        if pending.choose_person {
            r.target = body.trim_start_matches('@').to_owned();
            r.selector = None;
        } else {
            r.selector = Some(body.to_owned());
        }
        Some(Talk::Reply(r))
    }
    pub fn waiting(&self, p: &Profile, e: &Event, activation: &str) -> bool {
        self.0
            .lock()
            .unwrap()
            .pending
            .contains_key(&key(p, e, activation))
    }
    pub fn cancel(&self, p: &Profile, e: &Event, activation: &str) -> bool {
        self.0
            .lock()
            .unwrap()
            .pending
            .remove(&key(p, e, activation))
            .is_some()
    }
    pub fn validate(&self, p: &Profile, e: &Event) -> Result<(), String> {
        let mut s = self.0.lock().unwrap();
        s.prune();
        if p.platform == "twitch"
            && e.data["directedChannel"] == p.channel_id
            && s.messages.get(&p.id).is_some_and(|rows| {
                rows.iter().any(|m| {
                    m.channel == p.channel_id
                        && m.event.data["message_id"] == e.data["message_id"]
                        && m.event.user_id == e.user_id
                })
            })
        {
            return Ok(());
        }
        Err("A mensagem expirou, foi removida ou o canal mudou. Faça um novo pedido.".into())
    }
}
pub async fn execute(
    rt: &Arc<Runtime>,
    p: &Profile,
    e: &Event,
    r: ReplyRequest,
) -> Result<String, String> {
    if p.platform != "twitch" {
        return Err("Respostas direcionadas por solicitação estão disponíveis nesta etapa apenas na Twitch.".into());
    }
    let activation = crate::listen::Config::read(&rt.db, &p.id).activation;
    let choice = {
        let mut s = rt.intents.replies.0.lock().unwrap();
        s.prune();
        let choice = s.select(p, &r);
        if let Selection::Clarify(_, choose_person) = &choice {
            s.pending.insert(
                key(p, e, &activation),
                Pending {
                    at: Instant::now(),
                    profile: p.id.clone(),
                    request: r.clone(),
                    choose_person: *choose_person,
                },
            );
        }
        choice
    };
    let mut target=match choice{
  Selection::Found(e)=>e,
  Selection::Clarify(text,_)=>return Ok(text),
  Selection::Missing=>return Err("Não encontrei uma mensagem recente dessa pessoa neste canal. Use o @login exato e peça que ela envie uma mensagem; observo até 100 mensagens dos últimos cinco minutos.".into()),
 };
    target.data["directedChannel"] = p.channel_id.clone().into();
    target.data["directedReply"] = true.into();
    let answer = if r.exact {
        r.text
    } else {
        let knowledge = crate::knowledge::context(
            &rt.base,
            p,
            Some(&target),
            &format!("{} {}", target.message, r.text),
        );
        if knowledge.trim().is_empty() {
            return Err("Não há conhecimento cadastrado para esta resposta. Cadastre as informações em IA ou use 'diga para @pessoa: texto exato'.".into());
        }
        let opts = crate::ai::Options {
            knowledge,
            anchor: "message".into(),
            length: "free".into(),
            ..crate::ai::Options::defaults(p)
        };
        let instruction=format!("Responda à mensagem da pessoa seguindo o pedido autorizado: {}. Use somente fatos presentes no conhecimento cadastrado. Se faltar informação, diga que não tem essa informação. Não diga que executou ações e não invente dados.",r.text);
        crate::ai::conversation(&rt.http, &rt.base, p, &target, &instruction, &[], &opts).await?
    };
    rt.intents.replies.validate(p, &target)?;
    let flow = Flow {
        reply_to: true,
        ..Default::default()
    };
    rt.send_with(p, &target, &answer, Some(&flow)).await?;
    Ok(format!(
        "Respondi a @{} no fio da mensagem.",
        target.data["chatter_user_login"]
            .as_str()
            .unwrap_or(&target.user)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn profile() -> Profile {
        serde_json::from_value(json!({"id":"p","name":"P","platform":"twitch","channel":"canal","channelId":"1","botId":"9","clientId":"c"})).unwrap()
    }
    fn event(id: &str, user: &str, login: &str, text: &str) -> Event {
        serde_json::from_value(json!({"id":format!("notification-{id}"),"profileId":"p","kind":"chat","user":user,"userId":login,"message":text,"data":{"broadcaster_user_id":"1","chatter_user_login":login,"message_id":id,"replyable_message_id":id}})).unwrap()
    }
    fn request(target: &str) -> ReplyRequest {
        ReplyRequest {
            target: target.into(),
            text: "Olá!".into(),
            exact: true,
            selector: None,
        }
    }
    #[test]
    fn selects_real_message_id_not_notification_and_deduplicates() {
        let p = profile();
        let replies = Replies::default();
        let e = event("m1", "Ana", "ana123", "qual teclado?");
        replies.observe(&p, &e);
        replies.observe(&p, &e);
        let Selection::Found(found) = replies.0.lock().unwrap().select(&p, &request("Ana")) else {
            panic!("one actual message")
        };
        assert_eq!(found.data["message_id"], "m1");
        assert_ne!(found.id, "m1");
    }
    #[test]
    fn asks_for_unique_snippet_and_exact_login_wins_display_collision() {
        let p = profile();
        let replies = Replies::default();
        replies.observe(&p, &event("m1", "Ana", "ana123", "qual teclado?"));
        replies.observe(&p, &event("m2", "Ana", "ana123", "qual microfone?"));
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &request("Ana")),
            Selection::Clarify(_, false)
        ));
        let mut r = request("Ana");
        r.selector = Some("teclado".into());
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &r),
            Selection::Found(_)
        ));
        replies.observe(&p, &event("m3", "Ana", "other", "oi"));
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &request("Ana")),
            Selection::Clarify(_, true)
        ));
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &request("other")),
            Selection::Found(_)
        ));
    }
    #[test]
    fn excludes_tests_bots_wrong_channel_and_missing_real_id() {
        let p = profile();
        let replies = Replies::default();
        for n in 0..6 {
            let mut e = event("m1", "Ana", "ana123", "oi");
            match n {
                0 => e.simulated = true,
                1 => e.rehearsal = true,
                2 => e.user_id = "9".into(),
                3 => e.data["botliveTest"] = true.into(),
                4 => e.data["replyable_message_id"] = serde_json::Value::Null,
                _ => e.data["broadcaster_user_id"] = "other".into(),
            };
            replies.observe(&p, &e);
        }
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &request("Ana")),
            Selection::Missing
        ));
    }
    #[test]
    fn deletion_expiration_and_channel_change_prevent_queued_send() {
        let p = profile();
        let replies = Replies::default();
        let mut e = event("m1", "Ana", "ana123", "oi");
        replies.observe(&p, &e);
        e.data["directedChannel"] = "1".into();
        assert!(replies.validate(&p, &e).is_ok());
        let mut other = p.clone();
        other.channel_id = "2".into();
        assert!(replies.validate(&other, &e).is_err());
        let mut removed = e.clone();
        removed.kind = "chat.delete".into();
        replies.observe(&p, &removed);
        assert!(replies.validate(&p, &e).is_err());
        replies.observe(&p, &e);
        replies.0.lock().unwrap().messages.get_mut("p").unwrap()[0].at = Instant::now() - TTL;
        assert!(replies.validate(&p, &e).is_err());
    }
    #[test]
    fn clear_and_user_delete_only_remove_affected_messages() {
        let p = profile();
        let replies = Replies::default();
        let a = event("a", "Ana", "ana123", "oi");
        let b = event("b", "Bia", "bia123", "oi");
        replies.observe(&p, &a);
        replies.observe(&p, &b);
        let mut del = a;
        del.kind = "chat.deleteUser".into();
        replies.observe(&p, &del);
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &request("Ana")),
            Selection::Missing
        ));
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &request("Bia")),
            Selection::Found(_)
        ));
        del.kind = "chat.clear".into();
        replies.observe(&p, &del);
        assert!(matches!(
            replies.0.lock().unwrap().select(&p, &request("Bia")),
            Selection::Missing
        ));
    }
    #[test]
    fn clarification_is_scoped_expires_and_can_be_cancelled() {
        let p = profile();
        let replies = Replies::default();
        let mut e = event("x", "Streamer", "owner", "arroba teclado");
        let activation = "arroba";
        let k = key(&p, &e, activation);
        replies.0.lock().unwrap().pending.insert(
            k.clone(),
            Pending {
                at: Instant::now(),
                profile: p.id.clone(),
                request: request("Ana"),
                choose_person: false,
            },
        );
        let mut other = e.clone();
        other.user_id = "other".into();
        assert!(replies
            .interpret(&p, &other, activation, &Talk::Ignore)
            .is_none());
        assert!(
            matches!(replies.interpret(&p,&e,activation,&Talk::Ignore),Some(Talk::Reply(r)) if r.selector.as_deref()==Some("teclado"))
        );
        assert!(replies
            .interpret(&p, &e, activation, &Talk::Ignore)
            .is_none());
        for expired in [true, false] {
            replies.0.lock().unwrap().pending.insert(
                k.clone(),
                Pending {
                    at: if expired {
                        Instant::now() - Duration::from_secs(60)
                    } else {
                        Instant::now()
                    },
                    profile: p.id.clone(),
                    request: request("Ana"),
                    choose_person: true,
                },
            );
            if !expired {
                e.message = "arroba cancele".into();
                assert!(replies.cancel(&p, &e, activation));
            }
            assert!(!replies.waiting(&p, &e, activation) || expired);
            assert!(replies
                .interpret(&p, &e, activation, &Talk::Ignore)
                .is_none());
        }
    }
    #[test]
    fn bounded_buffer_and_disconnect_keep_profiles_isolated() {
        let p = profile();
        let replies = Replies::default();
        for n in 0..105 {
            replies.observe(&p, &event(&n.to_string(), "Ana", "ana123", "oi"));
        }
        assert_eq!(replies.0.lock().unwrap().messages["p"].len(), 100);
        let mut q = p.clone();
        q.id = "q".into();
        let mut e = event("q", "Bia", "bia123", "oi");
        e.profile_id = "q".into();
        replies.observe(&q, &e);
        replies.clear("p");
        assert!(matches!(
            replies.0.lock().unwrap().select(&q, &request("Bia")),
            Selection::Found(_)
        ));
    }
    #[tokio::test]
    async fn unsupported_platform_and_missing_knowledge_do_not_send() {
        let dir = tempfile::tempdir().unwrap();
        let rt = Runtime::new(dir.path().into()).unwrap();
        let mut p = profile();
        p.id = uuid::Uuid::new_v4().to_string();
        rt.db.save_profile(&p).unwrap();
        let mut e = event("e", "Streamer", "owner", "request");
        e.profile_id = p.id.clone();
        p.platform = "kick".into();
        assert!(execute(&rt, &p, &e, request("Ana"))
            .await
            .unwrap_err()
            .contains("Twitch"));
        p.platform = "twitch".into();
        let mut message = event("a", "Ana", "ana123", "qual teclado?");
        message.profile_id = p.id.clone();
        rt.intents.replies.observe(&p, &message);
        let mut r = request("Ana");
        r.exact = false;
        assert!(execute(&rt, &p, &e, r)
            .await
            .unwrap_err()
            .contains("conhecimento"));
    }
}
