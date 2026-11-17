//! Ações na Twitch executadas pela conta do bot: categoria, título, moderação,
//! VIP, modos do chat, destaque e menção.
//! O bot precisa ser moderador do canal (moderação, VIP, modos do chat) e editor
//! do canal (categoria e título). Sem isso a Twitch responde 401/403 e o erro
//! explica o que falta. Reautorizar o bot em Perfis concede os escopos novos.
use crate::{engine::Runtime, model::*};
use serde_json::{json, Value};
use std::{sync::Arc, time::{Duration, Instant}};
/// Operações aceitas pela ação "twitch" (campo tw_op).
pub const OPS:&[&str]=&["game","title","timeout","ban","unban","warn","vip","unvip","slow","slowoff","followers","followersoff","subsonly","subsonlyoff","emoteonly","emoteonlyoff","shoutout","mention","clip"];
/// Quem passou pelo chat fica aqui por 24 h para a fala livre achar nomes sem @.
const SEEN_TTL:Duration=Duration::from_secs(86400);
const SEEN_CAP:usize=2000;
/// Foto pública do canal ativo; não devolve tokens nem outros dados da conta.
pub async fn identity(rt:&Arc<Runtime>,p:&Profile)->Result<Value,String>{
 if p.platform!="twitch"||p.channel_id.is_empty(){return Ok(Value::Null)}
 let token=match crate::oauth::token(&rt.http,p,"channel").await{Ok(t)=>t,Err(_)=>crate::oauth::token(&rt.http,p,"bot").await?};
 let res=crate::helix::get(&rt.http,p,&token,"users",&[("id",p.channel_id.as_str())]).send().await.map_err(|_|"Foto da Twitch indisponível")?;
 if !res.status().is_success(){return Err("Foto da Twitch indisponível".into())}
 let v:Value=res.json().await.map_err(|_|"Identidade da Twitch inválida")?;
 parse_identity(&v,&p.channel_id)
}
fn parse_identity(v:&Value,id:&str)->Result<Value,String>{
 let user=v["data"].as_array().and_then(|rows|rows.iter().find(|u|u["id"].as_str()==Some(id))).ok_or("Canal não encontrado na Twitch")?;
 let image=user["profile_image_url"].as_str().unwrap_or("");
 let url=reqwest::Url::parse(image).map_err(|_|"Foto da Twitch inválida")?;
 if url.scheme()!="https"||url.host_str()!=Some("static-cdn.jtvnw.net")||!url.username().is_empty()||url.password().is_some(){return Err("Foto da Twitch inválida".into())}
 Ok(json!({"imageUrl":image,"displayName":user["display_name"].as_str().unwrap_or("")}))
}
#[cfg(test)] mod identity_tests{
 use super::*;
 #[test] fn foto_pertence_ao_canal_solicitado_e_nao_expoe_email(){
  let v=json!({"data":[{"id":"bot","profile_image_url":"https://static-cdn.jtvnw.net/bot.png"},{"id":"channel","display_name":"Canal","profile_image_url":"https://static-cdn.jtvnw.net/canal.png","email":"privado"}]});
  assert_eq!(parse_identity(&v,"channel").unwrap(),json!({"imageUrl":"https://static-cdn.jtvnw.net/canal.png","displayName":"Canal"}));
  assert!(parse_identity(&v,"outro").is_err());
  for image in ["","http://example.com/a","javascript:alert(1)","https://user:password@example.com/a"]{assert!(parse_identity(&json!({"data":[{"id":"channel","profile_image_url":image}]}),"channel").is_err());}
 }
}
pub(crate) fn login_chars(s:&str)->bool{!s.is_empty()&&s.len()<=25&&s.chars().all(|c|c.is_ascii_alphanumeric()||c=='_'||c=='-')}
fn mention_ok(s:&str)->bool{s.len()>=2&&login_chars(s)}
fn bare_ok(s:&str)->bool{s.len()>=4&&login_chars(s)}
/// Tira pontuação das bordas e minúsculas: "Maria," vira "maria".
fn clean_word(w:&str)->String{w.trim_matches(|c:char|!(c.is_ascii_alphanumeric()||c=='_'||c=='-')).to_lowercase()}
/// Anota quem falou no chat para a resolução de nomes sem @.
pub fn note_chatter(rt:&Arc<Runtime>,e:&Event){
 if e.kind!="chat"||e.simulated{return}
 let login=e.data["chatter_user_login"].as_str().map(str::to_owned).filter(|s|login_chars(&s.to_lowercase())).or_else(||{
  let u=e.user.to_lowercase();
  if !u.contains(char::is_whitespace)&&login_chars(&u){Some(u)}else{None}
 });
 let Some(login)=login else{return};
 let display=e.user.to_lowercase();
 let now=Instant::now();
 let mut map=rt.seen_chatters.lock().unwrap();
 map.retain(|_,(_,at)|now.saturating_duration_since(*at)<SEEN_TTL);
 if map.len()>=SEEN_CAP{
  let mut oldest:Vec<(String,Instant)>=map.iter().map(|(k,(_,at))|(k.clone(),*at)).collect();
  oldest.sort_by_key(|(_,at)|*at);
  for (k,_) in oldest.into_iter().take(map.len()-SEEN_CAP+1){map.remove(&k);}
 }
 map.insert(login.clone(),(login.clone(),now));
 if display!=login&&login_chars(&display){map.insert(display,(login,now));}
}
/// !setgame e !settitle digitados no chat: devolve (op, resto da mensagem).
/// Falar ou digitar é escolha de quem usa: os dois caminhos executam a mesma
/// operação pela conta do bot.
pub fn builtin_command(message:&str)->Option<(&str,&str)>{
 let first=message.split_whitespace().next()?;
 let op=if first.eq_ignore_ascii_case("!setgame"){"game"}else if first.eq_ignore_ascii_case("!settitle"){"title"}else{return None};
 let rest=message[first.len()..].trim_start_matches(|c:char|c.is_whitespace());
 Some((op,rest))
}
/// Totais do canal para as mensagens de alerta (seguidores, assinantes).
/// Usa a conta do canal, que já tem leitura de seguidores e inscrições.
/// Falha retorna None e as variáveis ficam vazias, sem quebrar o fluxo.
pub async fn channel_counts(rt:&Arc<Runtime>,p:&Profile)->(Option<i64>,Option<i64>){
 let Ok(token)=crate::oauth::token(&rt.http,p,"channel").await else{return (None,None)};
 let followers=crate::helix::get(&rt.http,p,&token,"channels/followers",&[("broadcaster_id",p.channel_id.as_str())]).send().await.ok().filter(|r|r.status().is_success());
 let subs=crate::helix::get(&rt.http,p,&token,"subscriptions",&[("broadcaster_id",p.channel_id.as_str())]).send().await.ok().filter(|r|r.status().is_success());
 async fn total(res:Option<reqwest::Response>)->Option<i64>{
  let v:Value=res?.json().await.ok()?;
  v["total"].as_i64()
 }
 (total(followers).await,total(subs).await)
}
/// Recompensas de pontos do canal (id, título, custo, estado). Leitura com a
/// conta do canal; erro vira mensagem para o Histórico de quem chamou.
pub async fn custom_rewards(rt:&Arc<Runtime>,p:&Profile)->Result<Value,String>{
 let token=channel_creds(rt,p).await?;
 let res=crate::helix::get(&rt.http,p,&token,"channel_points/custom_rewards",&[("broadcaster_id",p.channel_id.as_str())]).send().await.map_err(|_|"Não foi possível listar as recompensas".to_string())?;
 if !res.status().is_success(){return Err(format!("Recompensas recusadas pela Twitch: HTTP {}. Reautorize a conta do canal.",res.status().as_u16()))}
 let v:Value=res.json().await.map_err(|_|"Resposta de recompensas inválida".to_string())?;
 let list:Vec<Value>=v["data"].as_array().cloned().unwrap_or_default().into_iter().map(|r|json!({"id":r["id"],"title":r["title"],"cost":r["cost"],"enabled":r["is_enabled"],"paused":r["is_paused"],"input":r["is_user_input_required"],"image":r["image"]["url_2x"].as_str().or(r["default_image"]["url_2x"].as_str()).unwrap_or("")})).collect();
 // O canal volta junto: a tela mostra de qual canal é a lista, para não
 // procurar resgate no canal errado.
 Ok(json!({"channel":p.channel,"rewards":list}))
}
/// Erros de forma de uma recompensa nova, antes de gastar requisicao.
pub fn reward_shape_error(title:&str,cost:i64)->Option<String>{
 let t=title.trim();
 if t.is_empty(){return Some("Dê um nome para a recompensa.".into())}
 if t.chars().count()>45{return Some("O nome da recompensa pode ter no máximo 45 caracteres.".into())}
 if cost<1{return Some("O custo mínimo é 1 ponto.".into())}
 if cost>1_000_000{return Some("O custo pode chegar no máximo a 1.000.000 de pontos.".into())}
 None
}
/// Rejeição de criação explicada pelo caso certo: 401/403 é permissão da conta
/// do canal (a Twitch devolve 401 quando falta escopo); 400 traz o motivo no
/// corpo (nome repetido, custo fora do intervalo) e o texto dela é o nosso.
pub fn reward_rejection(status:u16,twitch_msg:Option<&str>)->String{
 match status{
  401|403=>"A Twitch recusou por permissão: reautorize a conta do canal em Perfis — é a autorização que concede a permissão de gerenciar resgates.".into(),
  400=>match twitch_msg{Some(m)=>format!("A Twitch recusou a recompensa: {m}"),None=>"A Twitch recusou a recompensa. Confira o nome (único no canal, até 45 caracteres) e o custo (mínimo 1).".into()},
  _=>format!("Recompensa recusada pela Twitch: HTTP {status}. {}",twitch_msg.unwrap_or("Tente novamente em instantes.")),
 }
}
/// Cria uma recompensa de pontos no canal pela conta do canal. A Twitch passa
/// a devolve-la na propria listagem (mesma API), sem esperar o painel propagar.
pub async fn create_reward(rt:&Arc<Runtime>,p:&Profile,title:&str,cost:i64,user_input:bool)->Result<Value,String>{
 if let Some(e)=reward_shape_error(title,cost){return Err(e)}
 let token=channel_creds(rt,p).await?;
 let res=crate::helix::post(&rt.http,p,&token,"channel_points/custom_rewards",&[("broadcaster_id",p.channel_id.as_str())]).json(&json!({"title":title.trim(),"cost":cost,"is_enabled":true,"is_user_input_required":user_input,"should_redemptions_skip_request_queue":false})).send().await.map_err(|_|"Não foi possível criar a recompensa".to_string())?;
 let status=res.status();
 if !status.is_success(){
  let twitch_msg=res.json::<Value>().await.ok().and_then(|v|v["message"].as_str().map(|s|s.to_string()));
  return Err(reward_rejection(status.as_u16(),twitch_msg.as_deref()));
 }
 let v:Value=res.json().await.map_err(|_|"Resposta de recompensa inválida".to_string())?;
 let r=v["data"].as_array().and_then(|a|a.first()).cloned().unwrap_or(Value::Null);
 if r["id"].is_null(){return Err("A Twitch não devolveu a recompensa criada. Ela pode existir já: atualize a lista.".into())}
 Ok(json!({"id":r["id"],"title":r["title"],"cost":r["cost"],"enabled":r["is_enabled"],"paused":r["is_paused"],"input":r["is_user_input_required"],"image":r["image"]["url_2x"].as_str().or(r["default_image"]["url_2x"].as_str()).unwrap_or("")}))
}
/// Marca o resgate como cumprido depois da automação. Falha nunca é silenciosa:
/// quem chamou registra no Histórico; sem permissão, pede a reautorização.
fn redemption_confirmed(v:&Value,reward:&str,id:&str)->bool{
 v["data"].as_array().is_some_and(|rows|rows.iter().any(|r|r["id"]==id&&r["reward"]["id"]==reward&&r["status"]=="FULFILLED"))
}
async fn fulfill_at(http:&reqwest::Client,client:&str,token:&str,broadcaster:&str,reward:&str,id:&str,endpoint:&str)->Result<(),String>{
 if reward.is_empty()||id.is_empty(){return Err("Resgate ou recompensa sem identificador".into())}
 let query=[("broadcaster_id",broadcaster),("reward_id",reward),("id",id)];
 let result=http.patch(endpoint).header("Client-Id",client).bearer_auth(token).query(&query).json(&json!({"status":"FULFILLED"})).send().await;
 let error=match result{
  Ok(res)=>{let status=res.status();let body=res.json::<Value>().await.unwrap_or(Value::Null);
   if status.is_success()&&redemption_confirmed(&body,reward,id){return Ok(())}
   if matches!(status.as_u16(),401|403){return Err("A Twitch recusou a confirmação. Reautorize a conta do canal; somente a aplicação que criou a recompensa pode gerenciá-la.".into())}
   format!("Resgate ainda não confirmado pela Twitch (HTTP {})",status.as_u16())
  },
  Err(_)=>"A resposta da Twitch não chegou; confirmação permanece pendente".into(),
 };
 // PATCH pode ter sido aceito e sua resposta perdida. Consultar antes de
 // repetir evita que um resgate já cumprido permaneça como erro indefinido.
 if let Ok(res)=http.get(endpoint).header("Client-Id",client).bearer_auth(token).query(&query).send().await{
  if res.status().is_success(){if let Ok(v)=res.json::<Value>().await{if redemption_confirmed(&v,reward,id){return Ok(())}}}
 }
 Err(error)
}
pub async fn fulfill_redemption(rt:&Arc<Runtime>,p:&Profile,reward_id:&str,redemption_id:&str)->Result<(),String>{
 let token=channel_creds(rt,p).await?;
 fulfill_at(&rt.http,&p.client_id,&token,&p.channel_id,reward_id,redemption_id,"https://api.twitch.tv/helix/channel_points/custom_rewards/redemptions").await
}
/// Link público de um clipe a partir do id devolvido pela Twitch.
pub fn clip_url(id:&str)->String{format!("https://clips.twitch.tv/{id}")}
/// Primeiro número da fala: "timeout 300" ou "slow 5".
fn first_number(message:&str)->Option<i64>{message.split_whitespace().filter_map(|w|w.parse::<i64>().ok()).find(|n|*n>=0)}
async fn user_id(rt:&Runtime,p:&Profile,login:&str)->Result<String,String>{crate::moderation::twitch_user_id(rt,p,login).await}
/// Resolve quem sofre a ação: @menção, nome visto no chat, alvo fixo do editor.
/// Quem causou o evento de plataforma (raid: o streamer que mandou a raid).
/// Só existe em eventos que trazem a pessoa — nada é presumido de nomes.
pub fn event_actor_login(e:&Event)->Option<String>{
 e.data["from_broadcaster_user_login"].as_str().map(str::trim).filter(|s|!s.is_empty()).map(|s|s.to_lowercase())
}
async fn resolve_login(rt:&Runtime,p:&Profile,e:&Event,a:&Action)->Result<(String,String),String>{
 let words:Vec<&str>=e.message.split_whitespace().collect();
 for w in &words{
  if w.starts_with('@')&&w.len()>1{
   let login=clean_word(&w[1..]);
   if mention_ok(&login){let id=user_id(rt,p,&login).await?;return Ok((login,id))}
  }
 }
 let found={
  let map=rt.seen_chatters.lock().unwrap();
  let mut hit=None;
  for w in words.iter().rev(){
   let name=clean_word(w);
   if bare_ok(&name){if let Some((login,_))=map.get(&name){hit=Some(login.clone());break}}
  }
  hit
 };
 if let Some(login)=found{let id=user_id(rt,p,&login).await?;return Ok((login,id))}
 let fixed=a.target.trim().trim_start_matches('@').to_lowercase();
 if login_chars(&fixed)&&fixed.len()>=2{let id=user_id(rt,p,&fixed).await?;return Ok((fixed,id))}
 Err("Não entendi quem. Fale @nome, use o nome de alguém do chat ou configure o alvo fixo na automação.".into())
}
fn guard_streamer(p:&Profile,login:&str,user_id:&str)->Result<(),String>{
 if user_id==p.channel_id||login.eq_ignore_ascii_case(&p.channel){return Err("O próprio streamer não pode levar esta ação".into())}
 Ok(())
}
async fn bot_creds(rt:&Runtime,p:&Profile)->Result<(String,String),String>{
 if p.platform!="twitch"||p.channel_id.is_empty()||p.bot_id.is_empty(){return Err("A ação na Twitch exige perfil Twitch com canal e bot autorizados".into())}
 let token=crate::oauth::token(&rt.http,p,"bot").await.map_err(|_|"Autorize novamente a conta do bot em Perfis para conceder as permissões novas".to_string())?;
 Ok((token,p.bot_id.clone()))
}
async fn channel_creds(rt:&Runtime,p:&Profile)->Result<String,String>{
 if p.platform!="twitch"||p.channel_id.is_empty(){return Err("A ação na Twitch exige perfil Twitch com a conta do canal autorizada".into())}
 crate::oauth::token(&rt.http,p,"channel").await.map_err(|_|"Autorize novamente a conta do canal em Perfis para conceder as permissões novas".to_string())
}
/// Categoria, título e VIP mexem no canal e executam com o token do canal
/// (a Twitch só aceita o dono do canal nesse endpoint). O resto executa
/// com o token do bot, que precisa ser moderador.
fn uses_channel_account(op:&str)->bool{matches!(op,"game"|"title"|"vip"|"unvip")}
/// Escopos que cada operação exige do token do bot.
fn required_scopes(op:&str)->&'static [&'static str]{
 match op{
  "game"|"title"=>&["channel:manage:broadcast"],
  "timeout"|"ban"|"unban"=>&["moderator:manage:banned_users"],
  "warn"=>&["moderator:manage:warnings"],
  "vip"|"unvip"=>&["channel:manage:vips"],
  "slow"|"slowoff"|"followers"|"followersoff"|"subsonly"|"subsonlyoff"|"emoteonly"|"emoteonlyoff"=>&["moderator:manage:chat_settings"],
  "clip"=>&["clips:edit"],
  "shoutout"=>&["moderator:manage:shoutouts"],
  "followage"=>&["moderator:read:followers"],
  "chat"=>&["user:write:chat"],
  _=>&[],
 }
}
/// Lê os escopos reais do token e cobra os que faltam, para a reautorização
/// não ser tentativa e erro: o Histórico diz exatamente o que reautorizar.
async fn require_scopes(rt:&Runtime,p:&Profile,account:&str,op:&str,token:&str)->Result<(),String>{
 let need=required_scopes(op);
 let expected_id=if account=="do canal"{p.channel_id.as_str()}else{p.bot_id.as_str()};
 let res=rt.http.get("https://id.twitch.tv/oauth2/validate").header("Authorization",format!("OAuth {token}")).send().await.map_err(|_|"Não foi possível conferir a autorização".to_string())?;
 if !res.status().is_success(){return Err(format!("Autorize novamente a conta {account} em Perfis"))}
 let v:Value=res.json().await.map_err(|_|"Resposta de autorização inválida".to_string())?;
 let uid=v["user_id"].as_str().unwrap_or("");
 let login=v["login"].as_str().unwrap_or("?");
 if !uid.is_empty()&&uid!=expected_id{return Err(format!("O token guardado é da conta {login}, diferente da conta registrada no perfil. Entre como a conta certa no navegador e reautorize a conta {account} em Perfis."))}
 let token_client=v["client_id"].as_str().unwrap_or("");
 if !token_client.is_empty()&&token_client!=p.client_id{return Err(format!("O token foi emitido para outro Client ID (o campo Client ID do perfil mudou depois da autorização). Confira o Client ID e reautorize a conta {account} em Perfis."))}
 if need.is_empty(){return Ok(())}
 let have:Vec<&str>=v["scopes"].as_array().map(|a|a.iter().filter_map(|s|s.as_str()).collect()).unwrap_or_default();
 let missing:Vec<&str>=need.iter().copied().filter(|s|!have.contains(s)).collect();
 if missing.is_empty(){return Ok(())}
 Err(format!("O token da conta {account} não tem os escopos: {}. Reautorize a conta {account} em Perfis usando a versão atual do programa.",missing.join(", ")))
}
/// Confere o token do bot antes de postar no chat: precisa ser da mesma conta
/// registrada no perfil, ter `user:write:chat` e o mesmo Client ID. Sem isso a
/// Twitch responde 400 e a tela só dizia "confira autorização".
pub(crate) async fn check_chat(rt:&Runtime,p:&Profile,token:&str)->Result<(),String>{
 require_scopes(rt,p,"do bot","chat",token).await
}
/// O alvo do clipe é o canal do perfil. Com o canal apontando para a conta do
/// bot (acontece quando a autorização é feita no navegador com a conta errada),
/// a Twitch responde "Channel offline" do canal errado — por isso a recusa aqui
/// explica o caminho em vez de deixar o erro solto.
fn clip_target(p:&Profile)->Result<&str,String>{
 if p.channel_id.is_empty(){return Err("O canal do perfil não está preenchido: autorize a conta do canal em Perfis.".into())}
 if p.channel_id==p.bot_id{return Err("O canal do perfil está apontando para a conta do bot, então os clipes sairiam do canal errado. Em Perfis, autorize a conta do canal com a sua conta de streamer.".into())}
 Ok(&p.channel_id)
}
/// Erros do clipe, sempre com o próximo passo: 404 é live desligada, 429 é
/// limite da Twitch, 401/403 é falta da permissão de clipes na conta do bot.
fn clip_refused(status:u16)->String{
 match status{
  404=>"Só dá para clipar com a live ligada.".into(),
  429=>"Clipe recusado: a Twitch limitou os pedidos agora. Espere alguns segundos e tente de novo.".into(),
  401|403=>"Clipe recusado: falta a permissão de clipes. Reautorize a conta do bot em Perfis (Autorizar conta do bot) — a autorização nova traz essa permissão.".into(),
  s=>format!("Clipe recusado pela Twitch: HTTP {s}. Confira se a live está ligada; se persistir, reautorize a conta do bot em Perfis."),
 }
}
fn refused(what:&str,status:u16)->String{
 match status{
  401=>format!("{what} recusado (HTTP 401). A Twitch recusou o chamador: categoria, título e VIP usam a conta do canal; o resto usa a conta do bot, que precisa ser moderadora. Confira a conta autorizada em Perfis e o ID do canal."),
  403=>format!("{what} recusado: a conta usada não tem o papel exigido (bot precisa ser moderador do canal para moderação e modos)."),
  429=>format!("{what} recusado: a Twitch limitou os pedidos agora. Tente em instantes."),
  _=>format!("{what} recusado: HTTP {status}."),
 }
}
/// Lê o motivo que a Twitch devolveu no corpo, para o Histórico mostrar a
/// causa exata em vez de só o HTTP.
async fn twitch_err(res:reqwest::Response,what:&str)->String{
 let status=res.status().as_u16();
 let detail=res.text().await.unwrap_or_default();
 let detail=detail.trim().chars().take(200).collect::<String>();
 let base=refused(what,status);
 if detail.is_empty(){base}else{format!("{base} Resposta da Twitch: {detail}")}
}
/// Nome do jogo vira o ID e o nome oficial que a API de canal exige. Devolve
/// None quando a Twitch não conhece o nome, para o chamador tentar outra
/// grafia antes de desistir.
async fn lookup_game(rt:&Runtime,p:&Profile,token:&str,name:&str)->Result<Option<(String,String)>,String>{
 let res=crate::helix::get(&rt.http,p,token,"games",&[("name",name)]).send().await.map_err(|_|"Não foi possível consultar o jogo na Twitch".to_string())?;
 if !res.status().is_success(){return Err(twitch_err(res,"Categoria").await)}
 let v:Value=res.json().await.map_err(|_|"Resposta de jogo inválida".to_string())?;
 Ok(Some((v["data"][0]["id"].as_str().unwrap_or("").to_owned(),v["data"][0]["name"].as_str().unwrap_or("").to_owned())).filter(|(id,_)|!id.is_empty()))
}
/// Palavras de ligação descartadas das bordas ao extrair o assunto da fala.
const FILLERS:&[&str]=&["para","pra","pro","o","a","os","as","um","uma","de","do","da","dos","das","no","na","nos","nas","por","favor","porfavor","jogo","categoria","titulo","título","jogar","troca","trocar","muda","mudar","coloca","colocar","bota","botar","ponha","poe","põe","agora","ai","aí","meu","minha"];
/// Remove a primeira ocorrência de `agulha` em `palheiro` sem diferenciar
/// maiúsculas de minúsculas, mantendo a caixa original do restante.
fn remove_first_case_insensitive(palheiro:&str,agulha:&str)->String{
 let lower=palheiro.to_lowercase();
 let Some(pos)=lower.find(&agulha.to_lowercase()) else{return palheiro.to_owned()};
 let before=lower[..pos].chars().count();
 let len=agulha.chars().count();
 let chars:Vec<char>=palheiro.chars().collect();
 let mut out:String=chars[..before].iter().collect();
 out.push_str(&chars[before+len..].iter().collect::<String>());
 out
}
/// Extrai o assunto da fala removendo a variação do gatilho que casou e as
/// palavras de ligação das bordas: "troca o jogo para minecraft" vira "minecraft".
/// A pontuação das bordas sai ("Minecraft." vira "Minecraft") mas a caixa
/// original é mantida para a busca na Twitch e para o título.
fn derive_subject(message:&str,pattern:&str)->String{
 let mut alts:Vec<String>=pattern.split(',').map(str::trim).filter(|s|!s.is_empty()).map(|s|s.to_owned()).collect();
 alts.sort_by_key(|s|std::cmp::Reverse(s.len()));
 let mut rest=message.to_owned();
 for alt in &alts{
  let next=remove_first_case_insensitive(&rest,alt);
  if next!=rest{rest=next;break}
 }
 let words:Vec<String>=rest.split_whitespace().map(|w|w.trim_matches(|c:char|!(c.is_alphanumeric()||c=='_'||c=='-')).to_owned()).filter(|w|!w.is_empty()).collect();
 let mut start=0;let mut end=words.len();
 while start<end&&FILLERS.contains(&words[start].to_lowercase().as_str()){start+=1}
 while end>start&&FILLERS.contains(&words[end-1].to_lowercase().as_str()){end-=1}
 words[start..end].join(" ").trim().to_owned()
}
/// Tira a palavra de ativação da fala ("Arroba. Troca o jogo..." vira
/// "Troca o jogo..."), para ela não vazar para o nome do jogo ou o alvo.
fn strip_activation(message:&str,activation:&str)->String{
 let mut stops:Vec<String>=activation.split(',').map(str::trim).filter(|s|!s.is_empty()).map(|s|s.to_owned()).collect();
 if stops.is_empty(){return message.to_owned()}
 stops.sort_by_key(|s|std::cmp::Reverse(s.len()));
 let mut rest=message.to_owned();
 for s in &stops{rest=remove_first_case_insensitive(&rest,s);}
 rest.trim_matches(|c:char|c.is_whitespace()|| matches!(c,'.'|','|'!'|'?'|':'|';'|'-')).to_owned().split_whitespace().collect::<Vec<_>>().join(" ")
}
fn title_case(s:&str)->String{
 s.split_whitespace().map(|w|{let mut c=w.chars();match c.next(){None=>String::new(),Some(f)=>f.to_uppercase().collect::<String>()+c.as_str()}}).collect::<Vec<_>>().join(" ")
}
async fn modify_channel(rt:&Runtime,p:&Profile,token:&str,body:Value,what:&str)->Result<(),String>{
 let res=crate::helix::patch(&rt.http,p,token,"channels",&[("broadcaster_id",p.channel_id.as_str())]).json(&body).send().await.map_err(|_|format!("Não foi possível alterar {what}"))?;
 if !res.status().is_success(){return Err(twitch_err(res,what).await)}
 Ok(())
}
async fn punish_as(rt:&Runtime,p:&Profile,token:&str,moderator:&str,action:&str,user_id:&str,reason:&str,seconds:u64)->Result<(),String>{
 let req=match action{
  "warn"=>crate::helix::post(&rt.http,p,token,"moderation/warnings",&[("broadcaster_id",p.channel_id.as_str()),("moderator_id",moderator)]).json(&json!({"data":{"user_id":user_id,"reason":reason}})),
  "timeout"|"ban"=>{
   let mut data=json!({"user_id":user_id,"reason":reason});
   if action=="timeout"{data["duration"]=json!(seconds.clamp(1,1209600));}
   crate::helix::post(&rt.http,p,token,"moderation/bans",&[("broadcaster_id",p.channel_id.as_str()),("moderator_id",moderator)]).json(&json!({"data":data}))
  },
  "unban"=>crate::helix::delete(&rt.http,p,token,"moderation/bans",&[("broadcaster_id",p.channel_id.as_str()),("moderator_id",moderator),("user_id",user_id)]),
  _=>return Err("Operação de moderação inválida".into())
 };
 let res=req.send().await.map_err(|_|"Falha ao moderar na Twitch".to_string())?;
 if !res.status().is_success(){return Err(twitch_err(res,"Moderação").await)}
 Ok(())
}
async fn chat_settings(rt:&Runtime,p:&Profile,token:&str,moderator:&str,body:Value)->Result<(),String>{
 let res=crate::helix::patch(&rt.http,p,token,"chat/settings",&[("broadcaster_id",p.channel_id.as_str()),("moderator_id",moderator)]).json(&body).send().await.map_err(|_|"Não foi possível ajustar o chat".to_string())?;
 if !res.status().is_success(){return Err(twitch_err(res,"Modo do chat").await)}
 Ok(())
}
async fn vip(rt:&Runtime,p:&Profile,token:&str,add:bool,user_id:&str)->Result<(),String>{
 let query=[("broadcaster_id",p.channel_id.as_str()),("user_id",user_id)];
 let res=if add{crate::helix::post(&rt.http,p,token,"channels/vips",&query).send().await}
 else{crate::helix::delete(&rt.http,p,token,"channels/vips",&query).send().await};
 let res=res.map_err(|_|"Falha ao alterar VIP na Twitch".to_string())?;
 if res.status().as_u16()==409{return Err("Limite de VIPs do canal atingido".into())}
 if !res.status().is_success(){return Err(twitch_err(res,"VIP").await)}
 Ok(())
}
/// Guarda o resultado para as ações seguintes do mesmo fluxo, como
/// `{{local.twitchGame}}` na mensagem de confirmação própria.
fn remember(variables:&mut Option<&mut crate::variables::Context>,rt:&Arc<Runtime>,p:&Profile,e:&Event,key:&str,value:Value){
 if let Some(v)=variables{
  // Sem a variável gravada a etapa seguinte falharia com "Variável ausente";
  // um erro aqui nunca pode passar em silêncio.
  if let Err(err)=v.change(&rt.db,p,e,key,"set",value){
   rt.log(&p.id,"twitch",&format!("Não guardei {key} para as próximas etapas: {err}"),"error");
  }
 }
}
/// Executa a operação da ação "twitch". `text` já vem renderizado.
/// Devolve a mensagem de confirmação para o chat e o Histórico.
/// `variables` recebe o resultado (jogo, título, alvo) quando presente.
pub async fn run(rt:&Arc<Runtime>,p:&Profile,e:&Event,a:&Action,text:&str,trigger:&str,mut variables:Option<&mut crate::variables::Context>)->Result<String,String>{
 if p.platform!="twitch"{return Err("A ação na Twitch só vale em perfil Twitch".into())}
 if crate::discord::from_discord(e).is_some(){return Err("A ação na Twitch não vale em mensagens vindas do Discord".into())}
 let (token,moderator)=if uses_channel_account(&a.tw_op){(channel_creds(rt,p).await?,String::new())}else{bot_creds(rt,p).await?};
 let account=if uses_channel_account(&a.tw_op){"do canal"}else{"do bot"};
 require_scopes(rt,p,account,&a.tw_op,&token).await?;
 match a.tw_op.as_str(){
  "game"=>{
   // Conteúdo vazio usa o que foi falado: tira a ativação, remove o gatilho
   // e as ligações.
   let mut name=text.trim().to_owned();
   if name.is_empty(){
    let cfg=crate::listen::Config::read(&rt.db,&p.id);
    name=derive_subject(&strip_activation(&e.message,&cfg.activation),trigger);
   }
   if name.is_empty(){return Err("Não entendi o nome do jogo. Fale como 'troca o jogo para Minecraft' ou configure o jogo fixo no conteúdo da ação.".into())}
   // "Minecraft ou AION2" são alternativas: tenta na ordem e usa a primeira
   // que a Twitch conhecer. Uma grafia só continua com o mesmo erro de antes.
   let candidates=crate::natural::split_ou(&name);
   let mut found:Option<(String,String)>=None;
   for candidate in &candidates{
    if let Some(hit)=lookup_game(rt,p,&token,candidate).await?{found=Some(hit);break}
    let titled=title_case(candidate);
    if &titled!=candidate{if let Some(hit)=lookup_game(rt,p,&token,&titled).await?{found=Some(hit);break}}
   }
   let (id,official)=match found{
    Some(hit)=>hit,
    None if candidates.len()==1=>return Err(format!("A Twitch não encontrou o jogo {}. Confira o nome ou configure o jogo fixo no conteúdo da ação.",candidates[0])),
    None=>return Err(format!("Não achei nenhuma categoria destas: {}. Confira os nomes.",candidates.join(", "))),
   };
   modify_channel(rt,p,&token,json!({"game_id":id}),"Categoria").await?;
   let display=if official.is_empty(){name.clone()}else{official};
   let who=if e.kind=="voice"{p.channel.clone()}else{e.user.clone()};
   let done=format!("@{who} mudou o jogo para \"{display}\"!");
   remember(&mut variables,rt,p,e,"local.twitchGame",json!(display));
   remember(&mut variables,rt,p,e,"local.twitchGameId",json!(id));
   rt.log(&p.id,"twitch",&done,"success");Ok(done)
  }
  "title"=>{
   let mut title:String=text.trim().to_owned();
   if title.is_empty(){
    let cfg=crate::listen::Config::read(&rt.db,&p.id);
    title=derive_subject(&strip_activation(&e.message,&cfg.activation),trigger);
   }
   if title.is_empty(){return Err("Não entendi o novo título. Fale como 'troca o título para Ranked com viewers' ou configure o título fixo no conteúdo da ação.".into())}
   let title:String=title.chars().take(140).collect();
   modify_channel(rt,p,&token,json!({"title":title}),"Título").await?;
   let who=if e.kind=="voice"{p.channel.clone()}else{e.user.clone()};
   let done=format!("@{who} mudou o título para \"{title}\"!");
   remember(&mut variables,rt,p,e,"local.twitchTitle",json!(title));
   rt.log(&p.id,"twitch",&done,"success");Ok(done)
  }
  "timeout"|"ban"|"unban"|"warn"=>{
   let (login,user_id)=resolve_login(rt,p,e,a).await?;
   guard_streamer(p,&login,&user_id)?;
   let reason=if text.trim().is_empty(){"Regras da comunidade".to_string()}else{text.trim().chars().take(500).collect::<String>()};
   let seconds=if a.tw_op=="timeout"{first_number(&e.message).or(if a.value>0{Some(a.value)}else{None}).unwrap_or(60).clamp(1,1209600) as u64}else{0};
   punish_as(rt,p,&token,&moderator,&a.tw_op,&user_id,&reason,seconds).await?;
   let done=format!("{} aplicado a @{login} pelo bot",a.tw_op.as_str());
   remember(&mut variables,rt,p,e,"local.twitchTarget",json!(login));
   rt.log(&p.id,"twitch",&done,"success");Ok(done)
  }
  "vip"|"unvip"=>{
   let (login,user_id)=resolve_login(rt,p,e,a).await?;
   guard_streamer(p,&login,&user_id)?;
   vip(rt,p,&token,a.tw_op=="vip",&user_id).await?;
   let done=format!("{} aplicado a @{login} pelo bot",if a.tw_op=="vip"{"VIP"}else{"remoção de VIP"});
   remember(&mut variables,rt,p,e,"local.twitchTarget",json!(login));
   rt.log(&p.id,"twitch",&done,"success");Ok(done)
  }
  "slow"|"slowoff"|"followers"|"followersoff"|"subsonly"|"subsonlyoff"|"emoteonly"|"emoteonlyoff"=>{
   let body=match a.tw_op.as_str(){
    "slow"=>{let s=first_number(&e.message).or(if a.value>0{Some(a.value)}else{None}).unwrap_or(5).clamp(3,120);json!({"slow_mode":true,"slow_mode_wait_time":s})}
    "slowoff"=>json!({"slow_mode":false}),
    "followers"=>{let m=first_number(&e.message).or(if a.value>0{Some(a.value)}else{None}).unwrap_or(30).clamp(0,129600);json!({"follower_mode":true,"follower_mode_duration":m})}
    "followersoff"=>json!({"follower_mode":false}),
    "subsonly"=>json!({"subscriber_mode":true}),
    "subsonlyoff"=>json!({"subscriber_mode":false}),
    "emoteonly"=>json!({"emote_mode":true}),
    _=>json!({"emote_mode":false}),
   };
   chat_settings(rt,p,&token,&moderator,body).await?;
   let done=format!("Modo do chat ajustado pelo bot: {}",a.tw_op.as_str());
   rt.log(&p.id,"twitch",&done,"success");Ok(done)
  }
  "shoutout"=>{
   // Raid: o destaque é para quem chegou — o login vem do próprio evento, do
   // canal de origem (nunca do canal atual). Menção explícita continua vencendo.
   let raider=event_actor_login(e);
   let explicit=e.message.split_whitespace().any(|w|w.starts_with('@')&&w.len()>1);
   let login=if let (false,Some(login))=(explicit,raider){login}else{resolve_login(rt,p,e,a).await?.0};
   crate::platforms::shoutout(rt,p,&login).await?;
   let done=format!("Destaque para @{login} pelo bot");
   remember(&mut variables,rt,p,e,"local.twitchTarget",json!(login));
   rt.log(&p.id,"twitch",&done,"success");Ok(done)
  }
  "mention"=>{
   let (login,_)=resolve_login(rt,p,e,a).await?;
   let msg=text.trim();
   if msg.is_empty(){return Err("Escreva a mensagem no conteúdo da ação".into())}
   rt.send(p,e,&format!("@{login} {msg}")).await?;
   remember(&mut variables,rt,p,e,"local.twitchTarget",json!(login));
   Ok(format!("Resposta enviada para @{login}"))
  }
  "clip"=>{
   let target=clip_target(p)?;
    let res=crate::helix::post(&rt.http,p,&token,"clips",&[("broadcaster_id",target)]).send().await.map_err(|_|"Não foi possível pedir o clipe à Twitch. Confira a internet e tente de novo.".to_string())?;
   if !res.status().is_success(){
    let status=res.status().as_u16();
    let detail=res.text().await.unwrap_or_default();
    let detail=detail.trim().chars().take(200).collect::<String>();
    let base=clip_refused(status);
    return Err(if detail.is_empty(){base}else{format!("{base} Resposta da Twitch: {detail}")});
   }
   let v:Value=res.json().await.map_err(|_|"Resposta de clipe inválida".to_string())?;
   let id=v["data"][0]["id"].as_str().unwrap_or("").to_owned();
   if id.is_empty(){return Err("A Twitch não devolveu o clipe. Tente de novo em instantes.".into())}
   let url=clip_url(&id);
   remember(&mut variables,rt,p,e,"local.clipUrl",json!(url));
   let done=format!("Clipe criado: {url} — a Twitch termina de montar em instantes.");
   rt.log(&p.id,"twitch",&done,"success");Ok(done)
  }
  _=>Err("Ação na Twitch: escolha uma operação válida".into())
 }
}
// ---- Tempo de follow (consulta real da Twitch) ----

/// Desfecho da consulta de tempo de follow. Só `ok` traz `since`/`age`; os
/// demais trazem `note` com o próximo passo. Autorização recusada nunca vira
/// "não segue", e consulta falhada nunca vira "segue há zero dias".
#[derive(Clone)]
pub struct FollowInfo { pub result: String, pub note: String, pub since: String, pub age: String }

fn follow_fail(result:&str,note:String)->FollowInfo { FollowInfo{result:result.into(),note,since:String::new(),age:String::new()} }

use chrono::{Datelike,Timelike};
fn month_pt(m:u32)->&'static str { match m {1=>"janeiro",2=>"fevereiro",3=>"março",4=>"abril",5=>"maio",6=>"junho",7=>"julho",8=>"agosto",9=>"setembro",10=>"outubro",11=>"novembro",_=>"dezembro"} }

/// Data como se fala: "14 de março de 2026, às 21:05:09".
pub fn date_pt(y:i32,mo:u32,d:u32,h:u32,mi:u32,s:u32)->String { format!("{d} de {} de {y}, às {h:02}:{mi:02}:{s:02}",month_pt(mo)) }

fn plural(n:i32,one:&str,many:&str)->String { format!("{n} {}",if n==1{one}else{many}) }

fn days_in_month(y:i32,m:u32)->i32 {
 let first=chrono::NaiveDate::from_ymd_opt(y,m,1);
 let (ny,nm)=if m==12 {(y+1,1)} else {(y,m+1)};
 match (first,chrono::NaiveDate::from_ymd_opt(ny,nm,1)) {(Some(a),Some(b))=>(b-a).num_days() as i32,_=>30}
}

/// Tempo decorrido em português, com plural certo: "2 anos, 3 meses e 5 dias",
/// "1 mês e 2 dias", "3 horas e 12 minutos", "menos de um minuto".
pub fn span_pt(start:chrono::NaiveDateTime,end:chrono::NaiveDateTime)->String {
 if end<=start {return "menos de um minuto".into()}
 let sd=start.date();let ed=end.date();
 let total_days=(ed-sd).num_days();
 if total_days==0 {
  let secs=(end-start).num_seconds();
  let (h,mi)=(secs/3600,(secs%3600)/60);
  if h>0 {return format!("{} e {}",plural(h as i32,"hora","horas"),plural(mi as i32,"minuto","minutos"))}
  if mi>0 {return plural(mi as i32,"minuto","minutos")}
  return "menos de um minuto".into();
 }
 let (sy,sm,sd_)=(sd.year(),sd.month(),sd.day());
 let (ey,em,ed_)=(ed.year(),ed.month(),ed.day());
 let mut y=ey-sy;let mut m=em as i32-sm as i32;let mut d=ed_ as i32-sd_ as i32;
 if d<0 {m-=1;d+=days_in_month(sy,sm)}
 if m<0 {y-=1;m+=12}
 let mut parts:Vec<String>=Vec::new();
 if y>0 {parts.push(plural(y,"ano","anos"))}
 if m>0 {parts.push(plural(m,"mês","meses"))}
 if d>0 {parts.push(plural(d,"dia","dias"))}
 if parts.is_empty(){return "menos de um dia".into()}
 let last=parts.pop().unwrap();
 if parts.is_empty(){last}else{format!("{} e {}",parts.join(", "),last)}
}

/// Resposta de GET /users?login= → Some((id, nome para exibição)).
pub fn user_from_payload(body:&str)->Option<(String,String)> {
 let v:Value=serde_json::from_str(body).ok()?;
 let u=v.get("data")?.as_array()?.first()?;
 let id=u.get("id")?.as_str()?.to_owned();
 let name=u.get("display_name").or_else(||u.get("login"))?.as_str()?.to_owned();
 Some((id,name))
}

/// Resposta de GET /channels/followers para um usuário: Ok(Some(data)) segue,
/// Ok(None) não segue, Err é resposta inutilizável (nunca vira "zero dias").
pub fn followed_at_from_payload(body:&str)->Result<Option<String>,()> {
 let v:Value=serde_json::from_str(body).map_err(|_|())?;
 let arr=v.get("data").and_then(|d|d.as_array()).ok_or(())?;
 let Some(first)=arr.first() else {return Ok(None)};
 Ok(Some(first.get("followed_at").and_then(|s|s.as_str()).unwrap_or("").to_owned()))
}

/// Data ISO da Twitch → (data falada, campos para cálculo).
fn parse_iso(s:&str)->Option<chrono::DateTime<chrono::Utc>> {
 chrono::DateTime::parse_from_rfc3339(s).ok().map(|d|d.with_timezone(&chrono::Utc))
}

fn follow_cache()->&'static std::sync::Mutex<std::collections::HashMap<String,(std::time::Instant,FollowInfo)>> {
 static CACHE:std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String,(std::time::Instant,FollowInfo)>>> = std::sync::OnceLock::new();
 CACHE.get_or_init(||std::sync::Mutex::new(std::collections::HashMap::new()))
}

/// Tempo de follow consultado na Twitch: `followed_at` de
/// GET /channels/followers, com o token da conta do canal (moderator:read:followers).
/// Serve para follows anteriores à instalação — a data vem da Twitch, não de
/// histórico local. Consultas repetidas de mesmo canal e usuário usam cache
/// curto, sem esconder mudanças por muito tempo.
pub async fn follow_age(rt:&Arc<Runtime>,p:&Profile,target_login:&str,target_id:&str)->FollowInfo {
 let key=format!("{}\u{0}{}\u{0}{}",p.id,target_id,target_login.to_lowercase());
 if let Some(hit)=follow_cache().lock().unwrap().get(&key) {
  if hit.0.elapsed().as_secs()<60 {return hit.1.clone()}
 }
 let info=fetch_follow_age(rt,p,target_login,target_id).await;
 let mut cache=follow_cache().lock().unwrap();
 if cache.len()>512 {cache.clear()}
 cache.insert(key,(std::time::Instant::now(),info.clone()));
 info
}

async fn fetch_follow_age(rt:&Arc<Runtime>,p:&Profile,target_login:&str,target_id:&str)->FollowInfo {
 let mut uid=target_id.trim().to_owned();
 let mut name=target_login.trim().to_owned();
 let token=match channel_creds(rt,p).await {Ok(t)=>t,Err(e)=>{return follow_fail("unauthorized",e)}};
 if let Err(err)=require_scopes(rt,p,"do canal","followage",&token).await {return follow_fail("unauthorized",err)}
 // 1) Identidade: o ID do evento de chat já resolve; só falta buscar quando a
 //    consulta é de um nome citado (API oficial, nunca palpite).
 if uid.is_empty() {
  if name.is_empty() {return follow_fail("invalid","Não entendi quem consultar.".into())}
  let login=name.trim_start_matches('@').to_lowercase();
  let res=crate::helix::get(&rt.http,p,&token,"users",&[("login",login.as_str())]).send().await;
  let res=match res {Ok(r)=>r,Err(_)=>{return follow_fail("unavailable","A Twitch não respondeu agora — tente em instantes.".into())}};
  let status=res.status().as_u16();
  if status==401||status==403 {return follow_fail("unauthorized","A conta do canal não tem permissão para consultar — reautorize a conta do canal em Perfis.".into())}
  if status==429 {return follow_fail("rate_limited","A Twitch limitou as consultas agora — tente em instantes.".into())}
  let body=res.text().await.unwrap_or_default();
  match user_from_payload(&body) {
   Some((id,nm))=>{uid=id;name=nm;},
   None=>{return follow_fail("not_found","não encontrei essa pessoa na Twitch.".into())}
  }
 }
 // 2) A consulta que importa: o vínculo atual de follow e a data da Twitch.
 let res=crate::helix::get(&rt.http,p,&token,"channels/followers",&[("broadcaster_id",p.channel_id.as_str()),("user_id",uid.as_str())]).send().await;
 let res=match res {Ok(r)=>r,Err(_)=>{return follow_fail("unavailable","A Twitch não respondeu agora — tente em instantes.".into())}};
 let status=res.status().as_u16();
 if status==401||status==403 {return follow_fail("unauthorized",format!("A conta do canal não tem permissão para consultar seguidores — reautorize a conta do canal em Perfis. (HTTP {status}.)"))}
 if status==429 {return follow_fail("rate_limited","A Twitch limitou as consultas agora — tente em instantes.".into())}
 if status<200||status>=300 {return follow_fail("unavailable",format!("A Twitch não respondeu agora (HTTP {status}) — tente em instantes."))}
 let body=res.text().await.unwrap_or_default();
 match followed_at_from_payload(&body) {
  Ok(None)=>follow_fail("not_following","não segue o canal.".into()),
  Ok(Some(at))=>{
   let Some(start)=parse_iso(&at) else {return follow_fail("invalid","a Twitch não informou a data do follow.".into())};
   let local=start.with_timezone(&chrono::Local);
   let now=chrono::Local::now();
   FollowInfo{result:"ok".into(),note:String::new(),since:date_pt(local.year(),local.month(),local.day(),local.hour(),local.minute(),local.second()),age:span_pt(start.naive_utc(),now.with_timezone(&chrono::Utc).naive_utc())}
  },
  Err(_)=>follow_fail("invalid","a Twitch devolveu uma resposta que não dá para ler.".into()),
 }
}


#[cfg(test)] mod tests {
 use super::*;

 async fn fulfillment_server(replies:Vec<(u16,Value)>)->(String,tokio::task::JoinHandle<Vec<String>>){
  use tokio::io::{AsyncReadExt,AsyncWriteExt};
  let server=tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();let endpoint=format!("http://{}/redemptions",server.local_addr().unwrap());
  let task=tokio::spawn(async move{
   let mut requests=Vec::new();
   for(code,body)in replies{
    let(mut socket,_)=server.accept().await.unwrap();let mut bytes=Vec::new();
    loop{
     let mut part=[0u8;4096];let n=socket.read(&mut part).await.unwrap();assert!(n>0);bytes.extend_from_slice(&part[..n]);
     if let Some(end)=bytes.windows(4).position(|w|w==b"\r\n\r\n"){
      let headers=String::from_utf8_lossy(&bytes[..end]).to_lowercase();
      let length=headers.lines().find_map(|l|l.strip_prefix("content-length:")).and_then(|s|s.trim().parse::<usize>().ok()).unwrap_or(0);
      if bytes.len()>=end+4+length{break}
     }
    }
    requests.push(String::from_utf8(bytes).unwrap());let body=body.to_string();
    socket.write_all(format!("HTTP/1.1 {code} Response\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",body.len()).as_bytes()).await.unwrap();
   }
   requests
  });(endpoint,task)
 }
 fn fulfilled_body()->Value{json!({"data":[{"id":"redemption-id","reward":{"id":"reward-id"},"status":"FULFILLED"}]})}
 #[tokio::test]
 async fn fulfillment_uses_redemption_payload_id_and_checks_returned_status(){
  let(endpoint,task)=fulfillment_server(vec![(200,fulfilled_body())]).await;
  fulfill_at(&reqwest::Client::new(),"client","fake-test-token","broadcaster","reward-id","redemption-id",&endpoint).await.unwrap();
  let requests=task.await.unwrap();let r=&requests[0];assert!(r.starts_with("PATCH "));assert!(r.contains("id=redemption-id"));assert!(r.contains("reward_id=reward-id"));assert!(r.contains("\"status\":\"FULFILLED\""));
 }
 #[tokio::test]
 async fn ambiguous_patch_is_reconciled_without_reapplying_any_voice(){
  let(endpoint,task)=fulfillment_server(vec![(400,json!({"message":"already fulfilled"})),(200,fulfilled_body())]).await;
  fulfill_at(&reqwest::Client::new(),"client","fake-test-token","broadcaster","reward-id","redemption-id",&endpoint).await.unwrap();
  let req=task.await.unwrap();assert!(req[0].starts_with("PATCH "));assert!(req[1].starts_with("GET "));
 }
 #[tokio::test]
 async fn twitch_success_with_wrong_redemption_is_not_accepted(){
  let wrong=json!({"data":[{"id":"another-id","reward":{"id":"reward-id"},"status":"FULFILLED"}]});
  let(endpoint,task)=fulfillment_server(vec![(200,wrong),(200,json!({"data":[]}))]).await;
  assert!(fulfill_at(&reqwest::Client::new(),"client","fake-test-token","broadcaster","reward-id","redemption-id",&endpoint).await.is_err());task.await.unwrap();
 }
 #[tokio::test]
 async fn twitch_auth_failure_is_explicit_and_never_claims_fulfilled(){
  let(endpoint,task)=fulfillment_server(vec![(403,json!({"message":"forbidden"}))]).await;
  let err=fulfill_at(&reqwest::Client::new(),"client","fake-test-token","broadcaster","reward-id","redemption-id",&endpoint).await.unwrap_err();assert!(err.contains("Reautorize"));task.await.unwrap();
 }
 #[test]
 fn unfulfilled_or_canceled_status_is_not_a_confirmed_delivery(){
  for status in ["UNFULFILLED","CANCELED"]{assert!(!redemption_confirmed(&json!({"data":[{"id":"id","reward":{"id":"reward"},"status":status}]}),"reward","id"));}
  assert!(!redemption_confirmed(&Value::Null,"reward","id"));
 }
 #[test] fn a_limpeza_acha_nomes_na_fala(){
  assert_eq!(clean_word("Maria,"),"maria");
  assert_eq!(clean_word("@troll123"),"troll123");
  assert!(mention_ok("troll123"));
  assert!(!mention_ok("a"));
  assert!(bare_ok("maria"));
  assert!(!bare_ok("no"));
 }
 #[test] fn categoria_titulo_e_vip_usam_a_conta_do_canal(){
  for op in ["game","title","vip","unvip"]{assert!(uses_channel_account(op),"{op} mexe no canal")}
  for op in ["timeout","ban","unban","warn","slow","slowoff","followers","shoutout","mention","clip"]{assert!(!uses_channel_account(op),"{op} usa o bot")}
 }
 #[test] fn cada_operacao_cobra_seu_escopo(){
  assert_eq!(required_scopes("game"),&["channel:manage:broadcast"]);
  assert_eq!(required_scopes("title"),&["channel:manage:broadcast"]);
  assert_eq!(required_scopes("ban"),&["moderator:manage:banned_users"]);
  assert_eq!(required_scopes("warn"),&["moderator:manage:warnings"]);
  assert_eq!(required_scopes("vip"),&["channel:manage:vips"]);
  assert_eq!(required_scopes("slow"),&["moderator:manage:chat_settings"]);
  assert_eq!(required_scopes("clip"),&["clips:edit"]);
  assert!(required_scopes("mention").is_empty());
  assert_eq!(required_scopes("shoutout"),&["moderator:manage:shoutouts"],"destaque nativo cobra a permissão de destaque");
 }
 #[test] fn comandos_nativos_separam_operacao_e_texto(){
  assert_eq!(builtin_command("!setgame Valorant"),Some(("game","Valorant")));
  assert_eq!(builtin_command("!SETTITLE Ranked hoje"),Some(("title","Ranked hoje")));
  assert_eq!(builtin_command("!setgame"),Some(("game","")));
  assert_eq!(builtin_command("!oi"),None);
 }
 #[test] fn o_link_do_clipe_usa_o_id_da_twitch(){
  assert_eq!(clip_url("AbC123xYz"),"https://clips.twitch.tv/AbC123xYz");
 }
 /// Datas e durações faladas em português, com os segundos que o pedido exige.
 #[test] fn data_e_tempo_do_follow_falam_portugues(){
  assert_eq!(date_pt(2026,3,14,21,5,9),"14 de março de 2026, às 21:05:09");
  let start=chrono::NaiveDate::from_ymd_opt(2024,1,10).unwrap().and_hms_opt(0,0,0).unwrap();
  let anos=chrono::NaiveDate::from_ymd_opt(2026,3,14).unwrap().and_hms_opt(21,5,9).unwrap();
  assert_eq!(span_pt(start,anos),"2 anos, 2 meses e 4 dias");
  let mes=chrono::NaiveDate::from_ymd_opt(2024,2,12).unwrap().and_hms_opt(0,0,0).unwrap();
  assert_eq!(span_pt(start,mes),"1 mês e 2 dias");
  let um_ano=chrono::NaiveDate::from_ymd_opt(2025,1,10).unwrap().and_hms_opt(0,0,0).unwrap();
  assert_eq!(span_pt(start,um_ano),"1 ano");
  let horas=chrono::NaiveDate::from_ymd_opt(2024,1,10).unwrap().and_hms_opt(3,12,0).unwrap();
  assert_eq!(span_pt(start,horas),"3 horas e 12 minutos");
  assert_eq!(span_pt(anos,start),"menos de um minuto");
 }

 /// Cada resposta da Twitch vira o desfecho certo: seguir, não seguir, ilegível
 /// e data ausente nunca se confundem entre si.
 #[test] fn resposta_da_twitch_para_o_tempo_de_follow_e_interpretada_por_caso(){
  assert_eq!(followed_at_from_payload(r#"{"data":[{"user_id":"1","followed_at":"2020-01-01T00:00:00Z"}],"total":1}"#).unwrap().unwrap(),"2020-01-01T00:00:00Z");
  assert_eq!(followed_at_from_payload(r#"{"data":[],"total":3}"#).unwrap(),None,"lista vazia é não seguir (a permissão já foi validada antes)");
  assert!(followed_at_from_payload("isto não é json").is_err(),"resposta ilegível nunca vira data nem zero dias");
  assert_eq!(followed_at_from_payload(r#"{"data":[{"user_id":"1"}],"total":1}"#).unwrap().unwrap(),"","data ausente fica vazia e vira erro explicado");
  assert_eq!(user_from_payload(r#"{"data":[{"id":"123","login":"ana","display_name":"Ana"}]}"#).unwrap(),("123".to_string(),"Ana".to_string()));
  assert_eq!(user_from_payload(r#"{"data":[]}"#),None,"login inexistente é não encontrado");
 }

 /// A raid traz o canal de origem no evento: o destaque é para quem chegou,
 /// nunca para o canal atual — e o nome não é presumido de lugar nenhum.
 #[test] fn o_destaque_da_raid_usa_quem_mandou_a_raid(){
  let p=Profile{id:"p".into(),name:"P".into(),platform:"twitch".into(),channel:"canal".into(),channel_id:"1".into(),bot_id:"2".into(),client_id:String::new(),blocklist:vec![],topics:vec![],editors:vec![],third_party:false,ai:Default::default(),modules:json!({})};
  let mut e=Event{id:"m1".into(),profile_id:"p".into(),kind:"raid".into(),user:"RaidMan".into(),user_id:"78".into(),role:"everyone".into(),message:String::new(),data:json!({"from_broadcaster_user_login":"raidman","from_broadcaster_user_name":"RaidMan","viewers":42}),simulated:false,rehearsal:false};
  assert_eq!(event_actor_login(&e).as_deref(),Some("raidman"));
  e.kind="chat".into();e.data=json!({"message_id":"m1"});
  assert_eq!(event_actor_login(&e),None,"sem ator no evento, nada é presumido");
  let _=p;
 }

 /// O alvo do clipe nunca é a conta do bot: o canal errado faria a Twitch
 /// responder "Channel offline" de quem não está ao vivo.
 #[test] fn o_alvo_do_clipe_nunca_e_a_conta_do_bot(){
  let mut p=Profile{id:uuid::Uuid::new_v4().to_string(),name:"Canal".into(),platform:"twitch".into(),channel:"canal".into(),channel_id:"123".into(),bot_id:"456".into(),client_id:String::new(),blocklist:vec![],topics:vec![],editors:vec![],third_party:false,ai:Default::default(),modules:json!({})};
  assert_eq!(clip_target(&p).unwrap(),"123");
  p.bot_id="123".into();
  let err=clip_target(&p).unwrap_err();
  assert!(err.contains("conta do bot"),"o motivo explica o canal errado: {err}");
  assert!(err.contains("Perfis"),"e o próximo passo");
  p.channel_id=String::new();
  assert!(clip_target(&p).unwrap_err().contains("canal do perfil"),"canal vazio também é recusado");
 }

 /// Erro do clipe sempre diz o próximo passo: live, limite ou autorização.
 #[test] fn o_erro_do_clipe_diz_o_proximo_passo(){
  assert!(clip_refused(404).contains("live ligada"),"sem live é 404");
  assert!(clip_refused(429).contains("limitou os pedidos"),"limite da Twitch é 429");
  assert!(clip_refused(401).contains("Reautorize a conta do bot em Perfis"),"401 pede reautorização do bot");
  assert!(clip_refused(403).contains("Reautorize a conta do bot em Perfis"),"403 também");
  assert!(clip_refused(500).contains("se persistir"),"outros erros orientam o que fazer");
 }
 #[test] fn o_primeiro_numero_vira_duracao(){
  assert_eq!(first_number("timeout 300 por favor"),Some(300));
  assert_eq!(first_number("sem numero"),None);
 }
 #[test] fn o_assunto_sai_da_fala_sem_o_gatilho(){
  assert_eq!(derive_subject("troca o jogo para minecraft","troca o jogo, muda o jogo"),"minecraft");
  assert_eq!(derive_subject("muda o título para ranked com viewers","muda o título"),"ranked com viewers");
  assert_eq!(derive_subject("minecraft",""),"minecraft");
  assert_eq!(derive_subject("troca o jogo","troca o jogo"),"");
  assert_eq!(title_case("counter strike"),"Counter Strike");
 }
 #[test] fn a_ativacao_e_a_pontuacao_nao_vazam_para_o_nome(){
  assert_eq!(strip_activation("Arroba. Troca o jogo para Minecraft.","Arroba"),"Troca o jogo para Minecraft");
  assert_eq!(derive_subject("Troca o jogo para Minecraft.","troca o jogo, muda o jogo"),"Minecraft");
  assert_eq!(
   derive_subject(&strip_activation("Arroba. Troca o jogo para Minecraft.","Arroba"),"troca o jogo, muda o jogo"),
   "Minecraft");
 }
 #[test] fn rejeicao_de_recompensa_explica_o_caso_certo(){
  assert!(reward_rejection(401,None).contains("reautorize a conta do canal"),"401 é permissão, não forma");
  assert!(reward_rejection(403,None).contains("reautorize a conta do canal"),"403 também é permissão");
  assert!(reward_rejection(400,Some("nome repetido")).contains("nome repetido"),"400 repete o motivo da Twitch");
  assert!(reward_rejection(400,None).contains("45 caracteres"),"400 sem motivo fala de nome e custo");
  assert!(reward_rejection(500,None).contains("HTTP 500"),"fora disso, o status fica visível");
 }
 #[test] fn recompensa_nova_valida_a_forma_antes_de_gastar_requisicao(){
  assert!(reward_shape_error("",100).is_some(),"nome vazio recusa");
  assert!(reward_shape_error("   ",100).is_some(),"só espaço recusa");
  assert!(reward_shape_error("Voz Fina",0).is_some(),"custo 0 recusa");
  assert!(reward_shape_error("Voz Fina",-5).is_some(),"custo negativo recusa");
  assert!(reward_shape_error(&"x".repeat(46),100).is_some(),"nome de 46 caracteres recusa");
  assert!(reward_shape_error(&"x".repeat(45),100).is_none(),"nome de 45 caracteres passa");
  assert!(reward_shape_error("Voz Fina",1_000_001).is_some(),"custo acima do máximo recusa");
  assert!(reward_shape_error("Voz Fina",150).is_none(),"recompensa simples passa");
  assert!(reward_shape_error("  Voz Fina  ",150).is_none(),"espaço nas pontas é aparado");
 }
}
