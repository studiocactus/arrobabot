//! Registro persistente de entrega. Fica em module_state, incluído no backup;
//! nunca transforma uma falha de confirmação da Twitch em outra troca de voz.
use super::*;
const PREFIX: &str = "voiceDelivery:";
fn key(id: &str) -> String {
    format!("{PREFIX}{id}")
}
pub(super) fn id(e: &Event) -> Option<&str> {
    if e.kind != "redemption" || e.simulated || e.rehearsal || e.data["botliveTest"] == true {
        return None;
    }
    e.data["id"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 128)
}
pub(super) fn get(rt: &Runtime, p: &str, id: &str) -> Value {
    rt.db.module(p, &key(id))
}
pub(super) fn exists(rt: &Runtime, p: &str, id: &str) -> bool {
    get(rt, p, id).is_object()
}
fn change(rt: &Runtime, p: &str, id: &str, edit: impl FnOnce(&mut Value)) -> R<()> {
    let _lock = rt.voice_resgates.delivery.lock().unwrap();
    let mut v = get(rt, p, id);
    if !v.is_object() {
        return Err("Registro do resgate não encontrado".into());
    }
    edit(&mut v);
    v["updatedAt"] = json!(chrono::Utc::now().timestamp());
    rt.db.set_module(p, &key(id), &v)
}
pub(super) fn begin(rt: &Runtime, p: &Profile, e: &Event, binding: bool) -> R<bool> {
    let id = id(e).ok_or("Resgate sem identificador válido")?;
    let reward = e.data["reward"]["id"]
        .as_str()
        .filter(|s| !s.is_empty() && s.len() <= 128)
        .ok_or("Recompensa sem identificador válido")?;
    let _lock = rt.voice_resgates.delivery.lock().unwrap();
    if exists(rt, &p.id, id) {
        return Ok(false);
    }
    let at = chrono::Utc::now().timestamp();
    rt.db.set_module(&p.id,&key(id),&json!({"id":id,"rewardId":reward,"rewardName":e.data["reward"]["title"].as_str().unwrap_or("Recompensa de voz"),"phase":"received","binding":binding,"flowDone":binding,"flowOk":binding,"jobs":[],"createdAt":at,"updatedAt":at,"attempts":0,"nextAttempt":0,"message":"Resgate registrado; aguardando a voz"}))?;
    Ok(true)
}
pub(super) fn binding(rt: &Runtime, p: &str, e: &Event) -> bool {
    id(e).is_some_and(|id| get(rt, p, id)["binding"] == true)
}
pub(super) fn job(rt: &Runtime, p: &str, id: &str, item: &mut Queued) -> R<()> {
    item.delivery_job = uuid::Uuid::new_v4().to_string();
    let item_json = json!(&*item);
    change(rt, p, id, |v| {
        v["phase"] = json!("waiting");
        v["message"] = json!("Pedido preservado; aguardando aplicação");
        v["jobs"].as_array_mut().unwrap().push(json!({"id":item.delivery_job,"phase":"waiting","item":item_json,"message":"Aguardando aplicação"}));
    })
}
pub(super) fn stage(rt: &Runtime, item: &Queued, stage: &str, message: &str) -> R<()> {
    if item.redemption_id.is_empty() {
        return Ok(());
    }
    change(rt, &item.profile_id, &item.redemption_id, |v| {
        if let Some(j) = v["jobs"]
            .as_array_mut()
            .and_then(|a| a.iter_mut().find(|j| j["id"] == item.delivery_job))
        {
            j["phase"] = json!(stage);
            j["message"] = json!(message);
        }
        v["phase"] = json!(stage);
        v["message"] = json!(message);
    })
}
pub(super) fn flow_done(rt: &Runtime, p: &str, e: &Event, ok: bool) -> R<()> {
    let Some(id) = id(e) else { return Ok(()) };
    if !exists(rt, p, id) {
        return Ok(());
    }
    change(rt, p, id, |v| {
        if v["binding"] == true {
            return;
        }
        v["flowDone"] = json!(true);
        v["flowOk"] = json!(ok);
        if !ok {
            v["message"] =
                json!("A automação não terminou; confira a execução antes de confirmar o resgate");
        }
    })
}
pub(super) fn list(rt: &Runtime, p: &str) -> Vec<Value> {
    let rows = {
        let db = rt.db.0.lock().unwrap();
        let Ok(mut query)=db.prepare("SELECT data FROM module_state WHERE profile_id=?1 AND key LIKE 'voiceDelivery:%' AND CASE WHEN json_valid(data) THEN json_extract(data,'$.phase') ELSE 'invalid' END NOT IN ('fulfilled','dismissed') ORDER BY rowid DESC")else{return vec![]};
        let Ok(rows) = query.query_map([p], |r| r.get::<_, String>(0)) else {
            return vec![];
        };
        rows.filter_map(Result::ok).collect::<Vec<_>>()
    };
    rows.into_iter()
        .filter_map(|s| serde_json::from_str(&s).ok())
        .collect()
}
pub(super) fn summary(rt: &Runtime, p: &str) -> Value {
    let items = list(rt, p);
    let pending = items
        .iter()
        .filter(|v| v["phase"] != "fulfilled" && v["phase"] != "dismissed")
        .count();
    let visible=items.into_iter().filter(|v|v["phase"]!="fulfilled"&&v["phase"]!="dismissed").take(100).map(|v|json!({"id":v["id"],"rewardName":v["rewardName"],"phase":v["phase"],"message":v["message"],"createdAt":v["createdAt"],"updatedAt":v["updatedAt"],"attempts":v["attempts"],"canConfirm":ready(&v),
  "canRetryVoice":v["jobs"].as_array().is_some_and(|a|a.len()==1&&a.iter().all(|j|matches!(j["phase"].as_str(),Some("waiting"|"blocked"))))})).collect::<Vec<_>>();
    json!({"pending":pending,"items":visible})
}
fn ready(v: &Value) -> bool {
    v["flowDone"] == true
        && v["flowOk"] == true
        && v["jobs"]
            .as_array()
            .is_some_and(|jobs| !jobs.is_empty() && jobs.iter().all(|j| j["phase"] == "applied"))
}
pub(super) async fn confirm(rt: &Arc<Runtime>, p: &Profile) {
    let Ok(_gate) = rt.voice_resgates.confirmation.try_lock() else {
        return;
    };
    for v in list(rt, &p.id) {
        if !ready(&v)
            || v["phase"] == "fulfilled"
            || v["phase"] == "dismissed"
            || v["attempts"].as_u64().unwrap_or(0) >= 8
            || v["nextAttempt"].as_i64().unwrap_or(0) > chrono::Utc::now().timestamp()
        {
            continue;
        }
        let Some(id) = v["id"].as_str() else { continue };
        let reward = v["rewardId"].as_str().unwrap_or("");
        let attempts = v["attempts"].as_u64().unwrap_or(0) + 1;
        if change(rt, &p.id, id, |v| {
            v["phase"] = json!("confirming");
            v["attempts"] = json!(attempts);
            v["nextAttempt"] = json!(
                chrono::Utc::now().timestamp()
                    + ((5u64 * 2u64.pow(attempts.min(6) as u32)).min(300)) as i64
            );
            v["message"] = json!("Voz aplicada; aguardando confirmação da Twitch");
        })
        .is_err()
        {
            continue;
        }
        match super::fulfill(rt, p, reward, id).await {
            Ok(()) => {
                let _ = change(rt, &p.id, id, |v| {
                    v["phase"] = json!("fulfilled");
                    v["message"] = json!("Voz aplicada e resgate confirmado pela Twitch");
                });
            }
            Err(err) => {
                let _ = change(rt, &p.id, id, |v| {
                    v["phase"] = json!("confirming");
                    v["message"] = json!(format!("Voz aplicada, confirmação pendente: {err}"));
                });
                rt.log(
                    &p.id,
                    KIND,
                    &format!("Voz aplicada; confirmação do resgate permanece pendente: {err}"),
                    "error",
                );
            }
        }
    }
}
pub(super) fn retry_confirmation(rt: &Runtime, p: &str, id: &str) -> R<()> {
    let v = get(rt, p, id);
    if !ready(&v) {
        return Err(
            "A aplicação da voz ainda não foi confirmada. Este botão não repete a voz.".into(),
        );
    }
    change(rt, p, id, |v| {
        v["attempts"] = json!(0);
        v["nextAttempt"] = json!(0);
    })
}
pub(super) fn retry_items(rt: &Runtime, p: &str, id: &str) -> R<Vec<Queued>> {
    let v = get(rt, p, id);
    let jobs = v["jobs"].as_array().ok_or("Resgate não encontrado")?;
    if jobs.len() != 1
        || !jobs
            .iter()
            .all(|j| matches!(j["phase"].as_str(), Some("waiting" | "blocked")))
    {
        return Err(
            "A voz pode ter sido aplicada. Não será repetida automaticamente; confira a pendência."
                .into(),
        );
    }
    jobs.iter()
        .map(|j| {
            serde_json::from_value(j["item"].clone()).map_err(|_| "Pedido de voz inválido".into())
        })
        .collect()
}
pub(super) fn cancel_waiting(rt: &Runtime, p: &str, why: &str) {
    for v in list(rt, p) {
        if v["phase"] == "fulfilled" || v["phase"] == "dismissed" {
            continue;
        }
        let Some(id) = v["id"].as_str() else { continue };
        let _ = change(rt, p, id, |v| {
            for j in v["jobs"].as_array_mut().into_iter().flatten() {
                if j["phase"] == "waiting" {
                    j["phase"] = json!("blocked");
                    j["message"] = json!(why);
                }
            }
            if !ready(v) && v["phase"] != "applying" {
                v["phase"] = json!("blocked");
                v["message"] = json!(why);
            }
        });
    }
}

/// Não reclassificar uma troca incerta como se nunca tivesse sido enviada.
pub(super) fn blocked(rt: &Runtime, item: &Queued, message: &str) -> R<()> {
    change(rt, &item.profile_id, &item.redemption_id, |v| {
        if let Some(j) = v["jobs"]
            .as_array_mut()
            .and_then(|a| a.iter_mut().find(|j| j["id"] == item.delivery_job))
        {
            if matches!(j["phase"].as_str(), Some("waiting" | "blocked")) {
                j["phase"] = json!("blocked");
            }
            j["message"] = json!(message);
        }
        if !matches!(
            v["phase"].as_str(),
            Some("applying" | "applied" | "confirming" | "fulfilled")
        ) {
            v["phase"] = json!("blocked");
        }
        v["message"] = json!(message);
    })
}
pub(super) fn cancel_waiting_all(rt: &Runtime, why: &str) {
    for p in rt.db.profiles().unwrap_or_default() {
        cancel_waiting(rt, &p.id, why);
    }
}
