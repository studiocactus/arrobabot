//! Confirmed conversational actions reuse the existing Twitch and flow engines.
use crate::{
    engine::Runtime,
    model::{Action, Event, Profile},
    natural::Talk,
};
use serde_json::{json, Value};
use std::{future::Future, sync::Arc};

pub struct Report {
    pub state: &'static str,
    pub text: String,
    pub speech: String,
    pub steps: Value,
    pub draft: Value,
}

async fn update_with<F, Fut, C>(category: String, title: String, mut run: F, current: C) -> Report
where
    F: FnMut(&'static str, String) -> Fut,
    Fut: Future<Output = Result<String, String>>,
    C: Fn() -> bool,
{
    let mut rows = vec![
        json!({"label":"Categoria","value":category,"state":"not_started"}),
        json!({"label":"Título","value":title,"state":"not_started"}),
    ];
    for (i, (op, value)) in [("game", category), ("title", title)]
        .into_iter()
        .enumerate()
    {
        if !current() {
            rows[i]["state"] = "cancelled".into();
            rows[i]["detail"] = "A conexão ou configuração mudou; etapa não iniciada".into();
            break;
        }
        match run(op, value).await {
            Ok(message) => {
                rows[i]["state"] = "completed".into();
                rows[i]["detail"] = message.into();
            }
            Err(error) => {
                rows[i]["state"] = "unconfirmed".into();
                rows[i]["detail"] = error.chars().take(200).collect::<String>().into();
                break;
            }
        }
    }
    let successes = rows.iter().filter(|r| r["state"] == "completed").count();
    let state = if successes == 2 {
        "completed"
    } else if successes > 0 {
        "partial"
    } else {
        "failed"
    };
    let text = rows
        .iter()
        .map(|r| {
            let label = r["label"].as_str().unwrap();
            match r["state"].as_str().unwrap() {
                "completed" => format!(
                    "{label}: {} — {}",
                    if label == "Título" {
                        "confirmado"
                    } else {
                        "confirmada"
                    },
                    r["value"].as_str().unwrap()
                ),
                "unconfirmed" => format!(
                    "{label}: sem confirmação — {}",
                    r["detail"].as_str().unwrap()
                ),
                "cancelled" => format!("{label}: cancelada antes de iniciar"),
                _ => format!("{label}: não iniciada"),
            }
        })
        .collect::<Vec<_>>()
        .join(". ");
    let speech = rows
        .iter()
        .map(|r| {
            format!(
                "{}: {}",
                r["label"].as_str().unwrap(),
                match r["state"].as_str().unwrap() {
                    "completed" => "etapa concluída",
                    "unconfirmed" => "sem confirmação",
                    "cancelled" => "etapa cancelada",
                    _ => "etapa não iniciada",
                }
            )
        })
        .collect::<Vec<_>>()
        .join(". ");
    Report {
        state,
        text,
        speech,
        steps: json!(rows),
        draft: Value::Null,
    }
}

pub async fn execute(
    rt: &Arc<Runtime>,
    p: &Profile,
    e: &Event,
    talk: &Talk,
) -> Result<Report, String> {
    if e.profile_id != p.id {
        return Err("O pedido pertence a outro perfil".into());
    }
    let origin = if e.kind == "voice" {
        crate::intents::Origin::Voice
    } else {
        crate::intents::Origin::Chat
    };
    if !crate::intents::origin_ok(origin, e) {
        return Err("A origem não tem autorização para este pedido".into());
    }
    if !matches!(talk, Talk::UpdateLive { .. } | Talk::DraftCommand { .. }) {
        return Err("Pedido não suportado".into());
    }
    let cfg = crate::listen::Config::read(&rt.db, &p.id);
    let guard = rt.intents.assistant.claim(
        p,
        e,
        &cfg.activation,
        rt.db.module(&p.id, "voice")["naturalAi"] == true,
        talk,
    )?;
    let current = || {
        rt.db.profile(&p.id).is_ok_and(|fresh| {
            guard.current_for(
                &fresh,
                &crate::listen::Config::read(&rt.db, &p.id).activation,
            )
        })
    };
    if !current() {
        return Err("A configuração mudou. Faça um novo pedido.".into());
    }
    match talk {
        Talk::UpdateLive { category, title } => {
            let report = update_with(
                category.clone(),
                title.clone(),
                |op, text| async move {
                    let action = Action {
                        kind: "twitch".into(),
                        tw_op: op.into(),
                        ..Default::default()
                    };
                    crate::twitch_ops::run(rt, p, e, &action, &text, "", None).await
                },
                current,
            )
            .await;
            rt.log(
                &p.id,
                "intents",
                &report.text,
                if report.state == "completed" {
                    "success"
                } else {
                    "error"
                },
            );
            Ok(report)
        }
        Talk::DraftCommand { command, response } => {
            if e.role != "broadcaster" {
                return Err("Somente o streamer cria rascunhos por conversa".into());
            }
            let flow = crate::cmd_manager::create_draft(&rt.db, &p.id, command, response)?;
            rt.emit("flows-changed", json!({"profileId":p.id}));
            rt.log(
                &p.id,
                "intents",
                &format!("Rascunho desativado criado: {command}"),
                "success",
            );
            Ok(Report{state:"draft",speech:"Rascunho de comando criado desativado. Revise, teste e ative na tela Comandos.".into(),text:format!("Rascunho {command} criado desativado. Abra Comandos para revisar, testar e ativar."),steps:Value::Null,draft:json!(flow.id)})
        }
        _ => unreachable!(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    };
    #[tokio::test]
    async fn reports_both_actions_and_stops_without_retry_on_a_partial_failure() {
        for fail in [None, Some("game"), Some("title")] {
            let calls = Mutex::new(Vec::new());
            let report = update_with(
                "Minecraft".into(),
                "Construindo".into(),
                |op, text| {
                    calls.lock().unwrap().push((op, text));
                    std::future::ready(if fail == Some(op) {
                        Err("Resposta não chegou".into())
                    } else {
                        Ok("Confirmado".into())
                    })
                },
                || true,
            )
            .await;
            assert_eq!(
                calls.lock().unwrap().len(),
                if fail == Some("game") { 1 } else { 2 }
            );
            assert_eq!(
                report.state,
                match fail {
                    None => "completed",
                    Some("game") => "failed",
                    _ => "partial",
                }
            );
            assert_eq!(
                report.steps[1]["state"],
                if fail == Some("game") {
                    "not_started"
                } else if fail == Some("title") {
                    "unconfirmed"
                } else {
                    "completed"
                }
            );
        }
    }
    #[tokio::test]
    async fn spoken_summary_never_repeats_literal_values_as_commands() {
        let report = update_with(
            "Arroba".into(),
            "Bana usuario".into(),
            |_, _| std::future::ready(Ok("Confirmado".into())),
            || true,
        )
        .await;
        assert!(report.text.contains("Bana usuario"));
        assert!(!report.speech.contains("Bana"));
        assert!(!report.speech.contains("Arroba"));
        assert!(report.speech.contains("Categoria"));
        assert!(report.speech.contains("Título"));
    }
    #[tokio::test]
    async fn disconnection_after_first_action_never_starts_the_second() {
        let connected = AtomicBool::new(true);
        let calls = Mutex::new(Vec::new());
        let report = update_with(
            "Minecraft".into(),
            "Live".into(),
            |op, _| {
                calls.lock().unwrap().push(op);
                connected.store(false, Ordering::SeqCst);
                std::future::ready(Ok("OK".into()))
            },
            || connected.load(Ordering::SeqCst),
        )
        .await;
        assert_eq!(*calls.lock().unwrap(), vec!["game"]);
        assert_eq!(report.state, "partial");
        assert_eq!(report.steps[1]["state"], "cancelled");
    }
}
