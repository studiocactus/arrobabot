//! One transactional editor for the existing personality, voice and TTS data.
use crate::{engine::Runtime, model::Profile};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Settings {
    pub name: String,
    pub aliases: String,
    pub personality: String,
    pub spoken_replies: bool,
    pub natural_ai: bool,
    pub voice: String,
    pub rate: f64,
    pub limit: u16,
    pub microphone_enabled: bool,
    pub tts_enabled: bool,
}
fn read(c: &Connection, id: &str) -> Result<(Profile, Value, Value), String> {
    let raw: String = c
        .query_row("SELECT data FROM profiles WHERE id=?", [id], |r| r.get(0))
        .map_err(|_| "Perfil não encontrado")?;
    let p = serde_json::from_str(&raw).map_err(|_| "Perfil inválido")?;
    let module = |key: &str| -> Result<Value, String> {
        let raw: Option<String> = c
            .query_row(
                "SELECT data FROM module_state WHERE profile_id=? AND key=?",
                params![id, key],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        match raw {
            Some(raw) => serde_json::from_str(&raw)
                .map_err(|_| "Configuração inválida; confira o módulo original".into()),
            None => Ok(json!({})),
        }
    };
    Ok((p, module("voice")?, module("tts")?))
}
fn extract(p: &Profile, v: &Value, t: &Value) -> Settings {
    let names: Vec<_> = v["activation"]
        .as_str()
        .unwrap_or("")
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    Settings {
        name: names.first().unwrap_or(&"").to_string(),
        aliases: names.get(1..).unwrap_or(&[]).join(", "),
        personality: p.ai.personality.clone(),
        spoken_replies: v["spokenReplies"] != false,
        natural_ai: v["naturalAi"] == true,
        voice: t["voice"].as_str().unwrap_or("").into(),
        rate: t["rate"].as_f64().unwrap_or(1.0),
        limit: t["limit"].as_f64().unwrap_or(300.0) as u16,
        microphone_enabled: p.modules["voice"] == true,
        tts_enabled: p.modules["tts"] == true,
    }
}
fn result(p: &Profile, v: &Value, t: &Value) -> Value {
    let s = extract(p, v, t);
    let revision = serde_json::to_string(&s).unwrap();
    json!({"settings":s,"revision":revision})
}
pub fn operation(rt: &Runtime, op: &str, args: &Value) -> Result<Value, String> {
    let id = args["profileId"].as_str().ok_or("Selecione um perfil")?;
    let mut c = rt.db.0.lock().unwrap();
    if op == "assistant.settings.get" {
        let (p, v, t) = read(&c, id)?;
        return Ok(result(&p, &v, &t));
    }
    if op != "assistant.settings.save" {
        return Err("Operação do assistente desconhecida".into());
    }
    let s: Settings = serde_json::from_value(args["settings"].clone())
        .map_err(|_| "Confira os campos do assistente")?;
    let name = s.name.trim();
    if name.contains(',') || name.chars().any(char::is_control) {
        return Err("Informe um nome sem vírgulas ou quebras de linha".into());
    }
    let mut names = Vec::<String>::new();
    if !name.is_empty() {
        names.push(name.to_owned());
    }
    for alias in s
        .aliases
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        if !names.iter().any(|n| n.eq_ignore_ascii_case(alias)) {
            names.push(alias.into());
        }
    }
    let activation = names.join(", ");
    if activation.len() > 200 || activation.chars().any(char::is_control) {
        return Err("Os nomes de ativação devem caber em 200 bytes, sem quebras de linha".into());
    }
    let tx = c.transaction().map_err(|e| e.to_string())?;
    let (mut p, mut v, mut t) = read(&tx, id)?;
    if args["revision"].as_str()
        != Some(
            serde_json::to_string(&extract(&p, &v, &t))
                .unwrap()
                .as_str(),
        )
    {
        return Err("A configuração mudou em outra tela. Recarregue antes de salvar; suas alterações ainda estão no formulário.".into());
    }
    if !v.is_object() || !t.is_object() {
        return Err("Configuração de voz inválida; confira o módulo original".into());
    }
    v["activation"] = activation.into();
    v["spokenReplies"] = s.spoken_replies.into();
    v["naturalAi"] = s.natural_ai.into();
    t["voice"] = s.voice.into();
    t["rate"] = s.rate.into();
    t["limit"] = s.limit.into();
    p.ai.personality = s.personality;
    if p.modules["voice"] == true && !s.microphone_enabled {
        v["listen"] = false.into();
    }
    if !p.modules.is_object() {
        p.modules = json!({});
    }
    p.modules["voice"] = s.microphone_enabled.into();
    if (p.modules["tts"] == true) != s.tts_enabled {
        p.modules["tts"] = s.tts_enabled.into();
    }
    if !crate::listen::valid_config(&v) || !crate::tts::valid_config(&t) {
        return Err("Confira voz, velocidade e ativação. Nenhuma alteração foi salva.".into());
    }
    tx.execute(
        "UPDATE profiles SET data=? WHERE id=?",
        params![serde_json::to_string(&p).unwrap(), id],
    )
    .map_err(|e| e.to_string())?;
    for (key, value) in [("voice", &v), ("tts", &t)] {
        tx.execute("INSERT INTO module_state(profile_id,key,data) VALUES(?1,?2,?3) ON CONFLICT(profile_id,key) DO UPDATE SET data=excluded.data",params![id,key,value.to_string()]).map_err(|e|e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(result(&p, &v, &t))
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    fn setup() -> (tempfile::TempDir, Arc<Runtime>, Profile) {
        let d = tempfile::tempdir().unwrap();
        let rt = Runtime::new(d.path().into()).unwrap();
        let p:Profile=serde_json::from_value(json!({"id":uuid::Uuid::new_v4().to_string(),"name":"Canal","channel":"canal","platform":"twitch","modules":{"voice":true}})).unwrap();
        rt.db.save_profile(&p).unwrap();
        rt.db
            .set_module(
                &p.id,
                "voice",
                &json!({"activation":"server, arroba","micDevice":"physical","silenceMs":800}),
            )
            .unwrap();
        rt.db
            .set_module(&p.id, "tts", &json!({"limit":420,"rate":1.2}))
            .unwrap();
        (d, rt, p)
    }
    fn edit(rt: &Runtime, p: &Profile) -> Value {
        let mut value =
            operation(rt, "assistant.settings.get", &json!({"profileId":p.id})).unwrap();
        value["profileId"] = p.id.clone().into();
        value["settings"]["name"] = "Cactus".into();
        value["settings"]["personality"] = "Amigável e breve".into();
        value
    }
    #[tokio::test]
    async fn saves_existing_settings_atomically_without_changing_accounts_or_microphone() {
        let (_d, rt, p) = setup();
        let value = edit(&rt, &p);
        operation(&rt, "assistant.settings.save", &value).unwrap();
        let saved = rt.db.profile(&p.id).unwrap();
        assert_eq!(saved.name, p.name);
        assert_eq!(saved.ai.personality, "Amigável e breve");
        assert_eq!(saved.modules, p.modules);
        let v = rt.db.module(&p.id, "voice");
        assert_eq!(v["activation"], "Cactus, arroba");
        assert_eq!(v["micDevice"], "physical");
        assert_eq!(v["silenceMs"], 800);
        assert_eq!(rt.db.module(&p.id, "tts")["limit"], 420);
    }
    #[tokio::test]
    async fn rejects_stale_edits_and_invalid_values_without_partial_writes() {
        let (_d, rt, p) = setup();
        let mut value = edit(&rt, &p);
        value["settings"]["rate"] = 9.into();
        assert!(operation(&rt, "assistant.settings.save", &value).is_err());
        assert_eq!(
            rt.db.profile(&p.id).unwrap().ai.personality,
            p.ai.personality
        );
        value["settings"]["rate"] = 1.into();
        let mut v = rt.db.module(&p.id, "voice");
        v["activation"] = "outro".into();
        rt.db.set_module(&p.id, "voice", &v).unwrap();
        assert!(operation(&rt, "assistant.settings.save", &value)
            .unwrap_err()
            .contains("mudou"));
        assert_eq!(
            rt.db.profile(&p.id).unwrap().ai.personality,
            p.ai.personality
        );
    }
    #[tokio::test]
    async fn preserves_empty_activation_and_disables_capture_only_when_requested() {
        let (_d, rt, p) = setup();
        let mut v = rt.db.module(&p.id, "voice");
        v["activation"] = "".into();
        v["listen"] = true.into();
        rt.db.set_module(&p.id, "voice", &v).unwrap();
        let mut value =
            operation(&rt, "assistant.settings.get", &json!({"profileId":p.id})).unwrap();
        value["profileId"] = p.id.clone().into();
        value["settings"]["personality"] = "Breve".into();
        operation(&rt, "assistant.settings.save", &value).unwrap();
        assert_eq!(rt.db.module(&p.id, "voice")["activation"], "");
        assert_eq!(rt.db.module(&p.id, "voice")["listen"], true);
        let mut value =
            operation(&rt, "assistant.settings.get", &json!({"profileId":p.id})).unwrap();
        value["profileId"] = p.id.clone().into();
        value["settings"]["microphoneEnabled"] = false.into();
        operation(&rt, "assistant.settings.save", &value).unwrap();
        assert_eq!(rt.db.profile(&p.id).unwrap().modules["voice"], false);
        assert_eq!(rt.db.module(&p.id, "voice")["listen"], false);
        assert_eq!(rt.db.module(&p.id, "voice")["micDevice"], "physical");
    }
    #[tokio::test]
    async fn tts_automation_switch_is_independent_of_administrative_replies() {
        let (_d, rt, p) = setup();
        let mut value = edit(&rt, &p);
        value["settings"]["ttsEnabled"] = true.into();
        value["settings"]["spokenReplies"] = false.into();
        operation(&rt, "assistant.settings.save", &value).unwrap();
        assert_eq!(rt.db.profile(&p.id).unwrap().modules["tts"], true);
        assert_eq!(rt.db.module(&p.id, "voice")["spokenReplies"], false);
        let mut value =
            operation(&rt, "assistant.settings.get", &json!({"profileId":p.id})).unwrap();
        value["profileId"] = p.id.clone().into();
        value["settings"]["ttsEnabled"] = false.into();
        operation(&rt, "assistant.settings.save", &value).unwrap();
        assert_eq!(rt.db.profile(&p.id).unwrap().modules["tts"], false);
        assert_eq!(rt.db.module(&p.id, "voice")["spokenReplies"], false);
        assert_eq!(rt.db.profile(&p.id).unwrap().modules["voice"], true);
    }
    #[tokio::test]
    async fn merges_unrelated_changes_and_enforces_profile_access() {
        let (_d, rt, p) = setup();
        let value = edit(&rt, &p);
        let mut v = rt.db.module(&p.id, "voice");
        v["micDevice"] = "new-device".into();
        rt.db.set_module(&p.id, "voice", &v).unwrap();
        operation(&rt, "assistant.settings.save", &value).unwrap();
        assert_eq!(rt.db.module(&p.id, "voice")["micDevice"], "new-device");
        *rt.actor.lock().unwrap() = "stranger".into();
        assert!(crate::access::guard(&rt, "assistant.settings.save", &value).is_err());
    }
}
