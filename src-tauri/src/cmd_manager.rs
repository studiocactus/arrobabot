//! Gerenciador de comandos criados via chat da Twitch.
//! Permite a moderadores e streamers criar, editar e remover automacoes simples de texto.
//! Os comandos criados aqui viram fluxos normais e aparecem na pagina Comandos.
use crate::{db::Db, model::{Action, Flow, Trigger}};

/// Operacoes possiveis via !cmd.
#[derive(Debug, Clone, PartialEq)]
pub enum CmdOp {
 Add { name: String, response: String },
 Del { name: String },
 Edit { name: String, response: String },
 List,
}

/// Parsa a string do comando !cmd e retorna a operacao desejada.
///
/// Exemplos:
/// - `!cmd add !oi Ola` -> Ok(CmdOp::Add { name: "!oi", response: "Ola" })
/// - `!cmd del !oi` -> Ok(CmdOp::Del { name: "!oi" })
/// - `!cmd edit !oi Ola` -> Ok(CmdOp::Edit { name: "!oi", response: "Ola" })
/// - `!cmd list` -> Ok(CmdOp::List)
pub fn parse(input: &str) -> Result<CmdOp, String> {
 let parts: Vec<&str> = input.splitn(3, ' ').collect();
 if parts.len() < 2 || parts[0] != "!cmd" {
  return Err("Use: !cmd add !nome resposta, !cmd del !nome, !cmd edit !nome resposta ou !cmd list".to_string());
 }
 match parts[1] {
  "add" => {
   if parts.len() < 3 {
    return Err("Informe o nome do comando e a resposta. Ex: !cmd add !oi Ola!".to_string());
   }
   let mut name_parts = parts[2].splitn(2, ' ');
   let name = name_parts.next().unwrap_or("").trim();
   valid_name(name)?;
   let response = name_parts.next().unwrap_or("").trim().to_string();
   if response.is_empty() {
    return Err("Informe a resposta do comando".to_string());
   }
   Ok(CmdOp::Add { name: name.to_string(), response })
  }
  "del" => {
   if parts.len() < 3 {
    return Err("Informe o nome do comando para deletar. Ex: !cmd del !oi".to_string());
   }
   let name = parts[2].split_whitespace().next().unwrap_or("").trim();
   valid_name(name)?;
   Ok(CmdOp::Del { name: name.to_string() })
  }
  "edit" => {
   if parts.len() < 3 {
    return Err("Informe o nome do comando e a nova resposta. Ex: !cmd edit !oi Ola!".to_string());
   }
   let mut name_parts = parts[2].splitn(2, ' ');
   let name = name_parts.next().unwrap_or("").trim();
   valid_name(name)?;
   let response = name_parts.next().unwrap_or("").trim().to_string();
   if response.is_empty() {
    return Err("Informe a nova resposta do comando".to_string());
   }
   Ok(CmdOp::Edit { name: name.to_string(), response })
  }
  "list" => Ok(CmdOp::List),
  _ => Err("Acao invalida. Use: add, del, edit ou list".to_string()),
 }
}

fn valid_name(name: &str) -> Result<(), String> {
 if !name.starts_with('!') || name.len() < 2 {
  return Err("O nome do comando deve comecar com !, como !oi".to_string());
 }
 if name.contains(char::is_whitespace) {
  return Err("O nome do comando nao pode ter espaco".to_string());
 }
 Ok(())
}

fn same_command(pattern: &str, name: &str) -> bool {
 pattern.split(',').map(str::trim).any(|alt| alt.eq_ignore_ascii_case(name))
}

pub(crate) fn draft_name(name: &str) -> Result<(), String> {
    if !(2..=40).contains(&name.len())
        || !name.starts_with('!')
        || !name[1..]
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-'))
    {
        return Err("Use um comando como !discord, com até 40 caracteres, sem espaços".into());
    }
    Ok(())
}

/// A revisão, os conflitos e a inserção compartilham o mesmo bloqueio do banco.
/// O fluxo normal nasce desativado e não substitui nenhum comando existente.
pub(crate) fn check_draft(db:&Db,profile_id:&str,name:&str,response:&str)->Result<(),String>{draft_flow(db,profile_id,name,response,false).map(|_|())}
pub(crate) fn create_draft(db:&Db,profile_id:&str,name:&str,response:&str)->Result<Flow,String>{draft_flow(db,profile_id,name,response,true)}
fn draft_flow(
    db: &Db,
    profile_id: &str,
    name: &str,
    response: &str,
    persist:bool,
) -> Result<Flow, String> {
    use rusqlite::{params, OptionalExtension};
    use serde_json::Value;
    draft_name(name)?;
    if response.trim().is_empty()
        || response.chars().count() > 450
        || response.contains(['\n', '\r'])
    {
        return Err("Informe uma resposta de 1 a 450 caracteres".into());
    }
    let mut flow = chat_flow(
        profile_id,
        uuid::Uuid::new_v4().to_string(),
        name,
        response.into(),
    );
    flow.name = format!("Rascunho · {name}");
    flow.enabled = false;
    flow.trigger.cooldown = 5;
    flow.trigger.user_cooldown = 15;
    crate::model::validate_flow(&flow)?;
    let mut connection = db.0.lock().unwrap();
    let c = connection.transaction().map_err(|e| e.to_string())?;
    let raw: String = c
        .query_row("SELECT data FROM profiles WHERE id=?", [profile_id], |r| {
            r.get(0)
        })
        .map_err(|_| "Perfil não encontrado")?;
    let profile: crate::model::Profile =
        serde_json::from_str(&raw).map_err(|_| "Perfil inválido")?;
    if profile.third_party || profile.platform != "twitch" {
        return Err("Criação por conversa está disponível no próprio perfil Twitch".into());
    }
    if crate::model::blocked(response, &profile) {
        return Err("O texto não passou nas restrições do perfil".into());
    }
    let native = ["!cmd", "!settitle", "!setgame"];
    let module_commands = [
        (
            "points",
            vec!["!pontos", "!ranking", "!transferir", "!loja", "!resgatar"],
        ),
        (
            "songs",
            vec!["!musica", "!minhamusica", "!removermusica", "!musicas"],
        ),
        ("raffles", vec!["!ticket"]),
        ("queue",vec!["!fila","!entrar","!sair"]),
        ("discord",vec!["!discord"]),
        ("predictions",vec!["!bet"]),
        ("games", vec!["!roleta", "!duelo", "!aceitar", "!bingo"]),
    ];
    if name.to_ascii_lowercase().starts_with("!cmd")||native.iter().any(|n| name.eq_ignore_ascii_case(n))
        || module_commands.iter().any(|(key, commands)| {
            profile.modules[*key] == true && commands.iter().any(|n| name.eq_ignore_ascii_case(n))
        })
    {
        return Err(format!(
            "{name} já pertence a um comando nativo ou módulo ativo. Escolha outro nome."
        ));
    }
    let raw: Option<String> = c
        .query_row(
            "SELECT data FROM module_state WHERE profile_id=? AND key='voiceRedeem'",
            [profile_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(raw) = raw {
        let cfg: Value = serde_json::from_str(&raw)
            .map_err(|_| "Confira a configuração dos resgates de voz antes de criar comandos")?;
        if cfg["bindings"].as_array().is_some_and(|rows| {
            rows.iter().any(|r| {
                r["kind"] == "command" && same_command(r["command"].as_str().unwrap_or(""), name)
            })
        }) {
            return Err(format!(
                "{name} já está configurado no Voicemod. Escolha outro nome."
            ));
        }
    }
    for (module,key,default) in [("affinity","affinity","!match"),("raffles","community","!sorteio")]{
      if profile.modules[module]!=true{continue}
      let raw:Option<String>=c.query_row("SELECT data FROM module_state WHERE profile_id=? AND key=?",params![profile_id,key],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
      let cfg:Value=match raw{Some(raw)=>serde_json::from_str(&raw).map_err(|_|"Confira a configuração dos módulos antes de criar comandos")?,None=>Value::Null};
      let command=if module=="affinity"{cfg["command"].as_str()}else{cfg["raffle"]["keyword"].as_str()}.filter(|s|!s.trim().is_empty()).unwrap_or(default);
      if same_command(command,name){return Err(format!("{name} já pertence a um módulo ativo. Configure o recurso existente em Comunidade ou escolha outro nome."))}
    }
    {
        let mut statement = c
            .prepare("SELECT data FROM flows WHERE profile_id=?")
            .map_err(|e| e.to_string())?;
        let rows = statement
            .query_map([profile_id], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        for raw in rows {
            let old: Flow = serde_json::from_str(&raw.map_err(|e| e.to_string())?)
                .map_err(|_| "Confira os comandos existentes antes de criar um rascunho")?;
            if old.trigger.kind == "command" && same_command(&old.trigger.pattern, name) {
                return Err(format!(
                    "{name} já existe, inclusive se estiver desativado. Nada foi substituído."
                ));
            }
        }
    }
    if persist{
    c.execute(
        "INSERT INTO flows(id,profile_id,data) VALUES(?1,?2,?3)",
        params![flow.id, profile_id, serde_json::to_string(&flow).unwrap()],
    )
    .map_err(|e| e.to_string())?;
    }
    c.commit().map_err(|e| e.to_string())?;
    Ok(flow)
}


fn chat_flow(profile_id: &str, id: String, name: &str, response: String) -> Flow {
 Flow {
  id,
  profile_id: profile_id.to_owned(),
  name: name.to_owned(),
  trigger: Trigger { kind: "command".into(), pattern: name.to_owned(), ..Default::default() },
  actions: vec![Action { kind: "chat".into(), text: response, ..Default::default() }],
  ..Default::default()
 }
}

/// Executa a operacao no banco de dados.
/// Retorna a mensagem de sucesso ou erro para enviar ao chat.
pub fn execute(db: &Db, profile_id: &str, op: CmdOp) -> Result<String, String> {
 match op {
  CmdOp::Add { name, response } => {
   let flows = db.flows(profile_id).map_err(|e| e.to_string())?;
   if flows.iter().any(|f| f.trigger.kind == "command" && same_command(&f.trigger.pattern, &name)) {
    return Err(format!("O comando {name} ja existe. Use !cmd edit {name} nova resposta para alterar."));
   }
   let flow = chat_flow(profile_id, uuid::Uuid::new_v4().to_string(), &name, response);
   db.save_flow(&flow).map_err(|e| format!("Erro ao salvar fluxo: {e}"))?;
   Ok(format!("Comando {name} criado com sucesso!"))
  }
  CmdOp::Del { name } => {
   let flows = db.flows(profile_id).map_err(|e| e.to_string())?;
   let target = flows.iter().find(|f| f.trigger.kind == "command" && same_command(&f.trigger.pattern, &name));
   match target {
    Some(f) => {
     db.delete_flow(profile_id, &f.id).map_err(|e| format!("Erro ao deletar fluxo: {e}"))?;
     Ok(format!("Comando {name} removido."))
    }
    None => Err(format!("Comando {name} nao encontrado neste perfil.")),
   }
  }
  CmdOp::Edit { name, response } => {
   let flows = db.flows(profile_id).map_err(|e| e.to_string())?;
   let target = flows.iter().find(|f| f.trigger.kind == "command" && same_command(&f.trigger.pattern, &name));
   match target {
    Some(f) => {
     let mut updated = f.clone();
     updated.trigger.pattern = name.clone();
     updated.actions = vec![Action { kind: "chat".into(), text: response, ..Default::default() }];
     db.save_flow(&updated).map_err(|e| format!("Erro ao atualizar fluxo: {e}"))?;
     Ok(format!("Comando {name} atualizado com sucesso!"))
    }
    None => Err(format!("Comando {name} nao encontrado neste perfil.")),
   }
  }
  CmdOp::List => {
   let flows = db.flows(profile_id).map_err(|e| e.to_string())?;
   let mut names: Vec<String> = flows.iter()
    .filter(|f| f.enabled && f.trigger.kind == "command")
    .flat_map(|f| f.trigger.pattern.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect::<Vec<_>>())
    .collect();
   names.sort();
   names.dedup();
   if names.is_empty() {
    return Ok("Nenhum comando encontrado neste perfil.".to_string());
   }
   const MAX: usize = 10;
   let shown: Vec<String> = names.iter().take(MAX).cloned().collect();
   let mut text = String::from("Comandos: ");
   text.push_str(&shown.join(", "));
   if names.len() > MAX {
    text.push_str(&format!(" ... e mais {} (veja a pagina Comandos)", names.len() - MAX));
   }
   Ok(text)
  }
 }
}

#[cfg(test)]
mod tests {
 use super::*;
 #[test]
 fn test_parse_add() {
  assert_eq!(parse("!cmd add !oi Ola"), Ok(CmdOp::Add { name: "!oi".to_string(), response: "Ola".to_string() }));
 }
 #[test]
 fn test_parse_del() {
  assert_eq!(parse("!cmd del !oi"), Ok(CmdOp::Del { name: "!oi".to_string() }));
 }
 #[test]
 fn test_parse_edit() {
  assert_eq!(parse("!cmd edit !oi Tudo bem"), Ok(CmdOp::Edit { name: "!oi".to_string(), response: "Tudo bem".to_string() }));
 }
 #[test]
 fn test_parse_list() {
  assert!(matches!(parse("!cmd list"), Ok(CmdOp::List)));
 }
 #[test]
 fn test_parse_invalido() {
  let result = parse("comando aleatorio");
  assert!(result.is_err());
  assert!(result.unwrap_err().contains("Use:"));
 }
 #[test]
 fn test_parse_nome_sem_exclamacao() {
  assert!(parse("!cmd add oi Ola").is_err());
  assert!(parse("!cmd del oi").is_err());
 }
}

#[cfg(test)]mod draft_tests{
 use super::*;use crate::model::Profile;use serde_json::json;use std::sync::Arc;
 fn setup()->(tempfile::TempDir,Arc<Db>,Profile){let dir=tempfile::tempdir().unwrap();let db=Arc::new(Db::open(&dir.path().join("test.sqlite")).unwrap());let p:Profile=serde_json::from_value(json!({"id":uuid::Uuid::new_v4().to_string(),"name":"P","platform":"twitch","channel":"canal"})).unwrap();db.save_profile(&p).unwrap();(dir,db,p)}
 #[test]fn draft_is_disabled_and_preserves_existing_aliases(){
  let(_dir,db,p)=setup();check_draft(&db,&p.id,"!discord","Entre aqui").unwrap();assert!(db.flows(&p.id).unwrap().is_empty());let flow=create_draft(&db,&p.id,"!discord","Entre aqui").unwrap();assert!(!flow.enabled);assert_eq!(flow.actions[0].kind,"chat");assert_eq!(flow.actions[0].text,"Entre aqui");assert_eq!(flow.trigger.cooldown,5);assert_eq!(flow.trigger.user_cooldown,15);
  let mut existing=flow.clone();existing.trigger.pattern="!discord, !comunidade".into();db.save_flow(&existing).unwrap();assert!(create_draft(&db,&p.id,"!COMUNIDADE","Outro texto").is_err());assert_eq!(db.flows(&p.id).unwrap().len(),1);assert_eq!(db.flows(&p.id).unwrap()[0].actions[0].text,"Entre aqui");
 }
 #[test]fn draft_rejects_reserved_voice_module_and_invalid_names(){
  let(_dir,db,mut p)=setup();p.modules=json!({"points":true,"queue":true,"discord":true,"predictions":true,"affinity":true,"raffles":true});db.save_profile(&p).unwrap();db.set_module(&p.id,"affinity",&json!({"command":"!casal"})).unwrap();db.set_module(&p.id,"community",&json!({"raffle":{"keyword":"!participar"}})).unwrap();db.set_module(&p.id,"voiceRedeem",&json!({"bindings":[{"kind":"command","command":"!robo, !robot"}]})).unwrap();
  for name in ["!cmd","!cmdnovo","!setgame","!pontos","!fila","!discord","!bet","!casal","!participar","!ROBOT","semBang","!a,b","!a b"]{assert!(create_draft(&db,&p.id,name,"Texto").is_err(),"{name}");}assert!(db.flows(&p.id).unwrap().is_empty());
  p.third_party=true;db.save_profile(&p).unwrap();assert!(create_draft(&db,&p.id,"!novo","Texto").is_err());
 }
 #[test]fn concurrent_drafts_never_overwrite_or_create_duplicate_commands(){
  let(_dir,db,p)=setup();let barrier=Arc::new(std::sync::Barrier::new(2));let results=std::thread::scope(|scope|{let handles:Vec<_>=(0..2).map(|_|{let db=db.clone();let profile=p.id.clone();let barrier=barrier.clone();scope.spawn(move||{barrier.wait();create_draft(&db,&profile,"!teste","Original")})}).collect();handles.into_iter().map(|h|h.join().unwrap()).collect::<Vec<_>>()});assert_eq!(results.iter().filter(|r|r.is_ok()).count(),1);assert_eq!(db.flows(&p.id).unwrap().len(),1);
 }
}
