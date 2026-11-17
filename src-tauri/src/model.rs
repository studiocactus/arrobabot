use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Profile {
 pub id:String, pub name:String, pub platform:String, pub channel:String,
 #[serde(default)] pub channel_id:String,
 #[serde(default)] pub bot_id:String,
 #[serde(default)] pub client_id:String,
 #[serde(default)] pub blocklist:Vec<String>,
 #[serde(default)] pub topics:Vec<String>,
 #[serde(default)] pub editors:Vec<String>,
 /// Canal de terceiros: só a conta do bot é necessária; o ID do canal é
 /// resolvido pelo nome ao conectar. Apenas o proprietário pode usar o perfil.
 #[serde(default)] pub third_party:bool,
 #[serde(default)] pub ai:AiConfig,
 #[serde(default)] pub modules:Value,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct AiConfig {
 pub provider:String, pub endpoint:String, pub model:String,
 pub personality:String, pub temperature:f64, pub fallback:String,
 #[serde(default)] pub remember:bool,
 /// Base de conhecimento importada: entra no prompt quando ativada.
 #[serde(default="yes")] pub knowledge:bool,
 #[serde(default)] pub knowledge_nicho:String,
 #[serde(default="std_depth")] pub knowledge_depth:String,
 #[serde(default)] pub knowledge_off:Vec<String>,
 #[serde(default)] pub knowledge_source:String,
 /// Padrões para ações novas; cada ação pode sobrescrever com valor vazio herdando estes.
 #[serde(default)] pub anchor:String,
 #[serde(default)] pub answer_length:String,
 #[serde(default)] pub no_repeat:bool,
 /// Aprende fatos duradouros de quem conversa, guardando uma linha curta por
 /// pessoa. Desligado por padrão: nada é gravado além das falas optadas.
 #[serde(default)] pub learn_facts:bool,
}
fn yes()->bool {true}
fn std_depth()->String {"standard".into()}
impl Default for AiConfig {
 fn default()->Self { Self { provider:"ollama".into(), endpoint:"http://localhost:11434".into(), model:"".into(),personality:"Você é um bot amigável de uma comunidade de live. Responda em português, brevemente e com respeito.".into(),temperature:0.7,fallback:String::new(), remember:false, knowledge:true, knowledge_nicho:String::new(), knowledge_depth:std_depth(), knowledge_off:Vec::new(), knowledge_source:String::new(), anchor:String::new(), answer_length:String::new(), no_repeat:false, learn_facts:false } }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Flow {
 #[serde(default)] pub counter:bool,
 #[serde(default="timer_default")] pub timer_seconds:u64,
 #[serde(default)] pub audio:String,
 #[serde(default="full_volume")] pub audio_volume:f64,
 #[serde(default="send_chat")] pub send_type:String,
 #[serde(default="send_primary")] pub send_color:String,
 /// Responde no fio de quem disparou: reply na Twitch, citação no Discord.
 #[serde(default)] pub reply_to:bool,
 /// Identidade da função pronta (ex.: "tempo-de-follow") e a versão do formato.
 /// É ela que escolhe o editor adequado — nunca o nome do comando ou os textos,
 /// que o usuário pode editar. Vazio = automação comum.
 #[serde(default)] pub fn_id:String,
 #[serde(default)] pub fn_version:i64,
 /// Timer inteligente: categoria, prioridade, respostas alternadas, atividade
 /// mínima, limite por sessão e atraso inicial. Tudo opcional; ausente vale
 /// o comportamento clássico (sempre dispara no intervalo).
 #[serde(default="timer_category_default")] pub timer_category:String,
 #[serde(default="timer_priority_default")] pub timer_priority:String,
 #[serde(default)] pub timer_variants:Vec<String>,
 #[serde(default)] pub timer_min_messages:u64,
 #[serde(default="timer_window_default")] pub timer_window_secs:u64,
 #[serde(default)] pub timer_max_session:u64,
 #[serde(default)] pub timer_start_delay_secs:u64,
 pub id:String, pub profile_id:String, pub name:String, pub enabled:bool,
 pub trigger:Trigger, pub actions:Vec<Action>,
 #[serde(default)] pub layout:Value,
}
fn timer_default()->u64{300}
fn timer_category_default()->String{"personalizado".into()}
fn timer_priority_default()->String{"normal".into()}
fn timer_window_default()->u64{900}
fn enabled_true()->bool{true}
/// Categorias e prioridades aceitas pelos timers inteligentes.
pub const TIMER_CATEGORIES:[&str;7]=["interacao","comunidade","divulgacao","monetizacao","informacao","bemestar","personalizado"];
pub const TIMER_PRIORITIES:[&str;3]=["baixa","normal","alta"];
fn full_volume()->f64{1.0}
fn send_chat()->String{"chat".into()}
fn send_primary()->String{"primary".into()}
/// Fluxo montado em código (comandos, respostas TXT, testes) só declara o que
/// importa: o resto herda o mesmo padrão que a desserialização aplica.
impl Default for Flow {
 fn default()->Self { Self{
  counter:false,timer_seconds:timer_default(),audio:String::new(),audio_volume:full_volume(),
  send_type:send_chat(),send_color:send_primary(),reply_to:false,fn_id:String::new(),fn_version:0,
  timer_category:timer_category_default(),timer_priority:timer_priority_default(),timer_variants:Vec::new(),
  timer_min_messages:0,timer_window_secs:timer_window_default(),timer_max_session:0,timer_start_delay_secs:0,
  id:String::new(),profile_id:String::new(),name:String::new(),enabled:true,
  trigger:Trigger::default(),actions:Vec::new(),layout:Value::Null,
 } }
}
pub const SEND_TYPES:[&str;4]=["chat","announce","pin","shoutout"];
pub const SEND_COLORS:[&str;5]=["primary","blue","green","orange","purple"];
/// Ancoragem da resposta com IA e tamanho máximo dela.
pub const ANCHORS:[&str;4]=["all","message","chat","fixed"];
/// Modos aceitos pela ação de punição e os dois modos de escolher quem leva ela.
pub const PUNISH_MODES:[&str;3]=["timeout","ban","warn"];
pub const PUNISH_TARGETS:[&str;3]=["sender","first","random"];
pub const LENGTHS:[&str;3]=["short","medium","free"];
pub const KNOWLEDGE_DEPTHS:[&str;3]=["light","standard","full"];
/// True when the flow needs a message-sending action to make this delivery useful.
pub fn needs_message(f:&Flow)->bool{f.actions.iter().any(|a|matches!(a.kind.as_str(),"chat"|"ai"|"script"|"action.ref"))}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Trigger {
 pub kind:String, #[serde(default)] pub pattern:String,
 /// Nome da recompensa para exibição (o `pattern` guarda o ID estável).
 #[serde(default)] pub pattern_name:String,
 #[serde(default="everyone")] pub permission:String,
 #[serde(default)] pub cooldown:u64, #[serde(default)] pub user_cooldown:u64,
}
fn everyone()->String { "everyone".into() }
impl Default for Trigger {
 fn default()->Self { Self{kind:"chat".into(),pattern:String::new(),pattern_name:String::new(),permission:everyone(),cooldown:0,user_cooldown:0} }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Action {
 pub kind:String, #[serde(default)] pub text:String,
 #[serde(default)] pub target:String, #[serde(default)] pub value:i64,
 #[serde(default)] pub condition:String,
 /// Modo da ação de punição: silenciar, banir ou avisar. Só é usado por "punish".
 #[serde(default)] pub punish:String,
 /// Operação da ação na Twitch: setgame, settitle, timeout, ban, unban, warn,
 /// vip, unvip, slow, slowoff, followers, followersoff, subsonly, subsonlyoff,
 /// emoteonly, emoteonlyoff, shoutout ou mention. Só é usado por "twitch".
 #[serde(default)] pub tw_op:String,
 /// Operação do catálogo OBS permitido; só é usado por "obs".
 #[serde(default)] pub obs_op:String,
 /// Alvo da ação do OBS: nome da entrada, da fonte ou da cena.
 #[serde(default)] pub obs_target:String,
 /// Cena ou grupo explícito; vazio conserva a cena de programa atual.
 #[serde(default)] pub obs_scene:String,
 /// Nome do filtro, usado somente pelas operações filter_*.
 #[serde(default)] pub obs_filter:String,
 /// Duração temporária em segundos (0 = permanente). Só mutar, volume,
 /// mostrar e esconder restauram o estado anterior.
 #[serde(default)] pub obs_duration:u64,
 /// Etapa de condição: variável, operador, valor esperado e saída no falso
 /// ("stop" encerra o fluxo; "skip" pula a próxima etapa). Só vale em "condition".
 #[serde(default)] pub cond_var:String,
 #[serde(default)] pub cond_op:String,
 #[serde(default)] pub cond_value:String,
 #[serde(default)] pub cond_false:String,
 /// Etapa ligada ou pulada. Ausente em fluxos antigos vale ligada.
 #[serde(default="enabled_true")] pub enabled:bool,
 /// Controles da resposta com IA. Vazio ou ausente herda o padrão do perfil.
 #[serde(default)] pub ai_anchor:String,
 #[serde(default)] pub ai_knowledge:String,
 #[serde(default)] pub ai_length:String,
 #[serde(default)] pub ai_style:String,
 #[serde(default)] pub ai_no_repeat:Option<bool>,
 /// Resposta de reserva quando a IA não responde: texto determinístico que vai
 /// ao chat no lugar de deixar o fluxo parar. Vazio mantém o comportamento
 /// antigo (a falha da IA interrompe as próximas etapas).
 #[serde(default)] pub ai_fallback:String,
}
impl Default for Action {
 fn default()->Self { Self{kind:"chat".into(),text:String::new(),target:String::new(),value:0,condition:String::new(),punish:String::new(),tw_op:String::new(),obs_op:String::new(),obs_target:String::new(),obs_scene:String::new(),obs_filter:String::new(),obs_duration:0,cond_var:String::new(),cond_op:String::new(),cond_value:String::new(),cond_false:String::new(),ai_anchor:String::new(),ai_knowledge:String::new(),ai_length:String::new(),ai_style:String::new(),ai_no_repeat:None,ai_fallback:String::new(),enabled:true} }
}
impl Action {
 pub fn anchor<'a>(&'a self,ai:&'a AiConfig)->&'a str { self.pick(&self.ai_anchor,&ai.anchor,"all") }
 pub fn length<'a>(&'a self,ai:&'a AiConfig)->&'a str { self.pick(&self.ai_length,&ai.answer_length,"") }
 fn pick<'a>(&'a self,mine:&'a str,fallback:&'a str,empty:&'a str)->&'a str {
  if mine.is_empty() { if fallback.is_empty() {empty} else {fallback} } else {mine}
 }
 /// "" herda o perfil, "on"/"off" obriga.
 pub fn knowledge(&self,ai:&AiConfig)->bool {
  match self.ai_knowledge.as_str() { "on"=>true, "off"=>false, _=>ai.knowledge }
 }
 pub fn no_repeat(&self,ai:&AiConfig)->bool { self.ai_no_repeat.unwrap_or(ai.no_repeat) }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Event {
 pub id:String, pub profile_id:String, pub kind:String,
 #[serde(default)] pub user:String, #[serde(default)] pub user_id:String,
 #[serde(default="everyone")] pub role:String,
 #[serde(default)] pub message:String,
 #[serde(default)] pub data:Value,
 #[serde(default)] pub simulated:bool,
 // Ensaio: evento de teste (Modo Ensaio) — o overlay exibe o selo ENSAIO.
 #[serde(default)] pub rehearsal:bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Log {
 pub id:i64, pub profile_id:String, pub timestamp:String,
 pub kind:String, pub message:String, pub status:String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase")]
pub struct Note { pub path:String, pub content:String }
pub fn valid_id(id:&str)->bool { uuid::Uuid::parse_str(id).is_ok() }
pub fn blocked(text:&str, p:&Profile)->bool {
 let text=text.to_lowercase();
 p.blocklist.iter().any(|w| !w.trim().is_empty() && text.contains(&w.to_lowercase()))
}
pub fn permitted(required:&str, role:&str)->bool {
 match required {
 "everyone"=>true,
 "subscriber"=>matches!(role,"subscriber"|"moderator"|"broadcaster"),
 "moderator"=>matches!(role,"moderator"|"broadcaster"),
 "broadcaster"=>role=="broadcaster",
 _=>false,
 }
}
pub fn matches(t:&Trigger,e:&Event)->bool {
 if !permitted(&t.permission,&e.role) { return false; }
 match t.kind.as_str() {
 "timer"=>false, // Only the internal scheduler can execute periodic flows.
 "command"=>e.kind=="chat" && e.message.split_whitespace().next().is_some_and(|s| command_any(&t.pattern,s)),
 "contains"=>e.kind=="chat" && contains_any(&t.pattern,&e.message),
 "mention"=>e.kind=="chat" && mention_any(&t.pattern,&e.message),
 "voice"=>e.kind=="voice" && (t.pattern.is_empty()||contains_any(&t.pattern,&e.message)),
 "heartRate"=>crate::heart_rate::matches(&t.pattern,e),
 "redemption"=>e.kind=="redemption"&&(t.pattern.trim().is_empty()||e.data["reward"]["id"].as_str().is_some_and(|id|id==t.pattern.trim())),
 other=>other==e.kind,
 }
}
/// "Mensagem contém" aceita opções separadas por vírgula: basta uma delas aparecer
/// na mensagem. Sem vírgula o comportamento continua o de antes, um trecho só.
fn contains_any(pattern:&str,message:&str)->bool {
 if pattern.trim().is_empty() { return false; }
 let text=message.to_lowercase();
 pattern.split(',').map(str::trim).any(|alt|!alt.is_empty()&&text.contains(&alt.to_lowercase()))
}
/// "Comando de chat" aceita variações separadas por vírgula, como !whislist, !whishlist:
/// qualquer uma delas como primeira palavra da mensagem dispara o fluxo. Sem vírgula o
/// comportamento continua o de antes, um comando exato.
pub(crate) fn command_any(pattern:&str,first:&str)->bool {
 if pattern.trim().is_empty() { return false; }
 pattern.split(',').map(str::trim).any(|alt|!alt.is_empty()&&first.eq_ignore_ascii_case(alt))
}
/// "Chamada pelo nome do bot": dispara quando um dos nomes da lista aparece como
/// palavra inteira. Sem a barreira de palavra, "arromba" dispararia dentro de
/// "arrombado"; com ela, "@Arroba", "ArrobaSrv," e "chama o arromba" continuam passando.
pub fn mention_any(pattern:&str,message:&str)->bool {
 if pattern.trim().is_empty() { return false; }
 let text=message.to_lowercase();
 pattern.split(',').map(str::trim).filter(|n|!n.is_empty()).any(|n| {
  let name=n.to_lowercase();
  let mut from=0;
  while let Some(at)=text[from..].find(&name) {
   let start=from+at;let end=start+name.len();
   let before=text[..start].chars().next_back().is_none_or(|c|!c.is_alphanumeric());
   let after=text[end..].chars().next().is_none_or(|c|!c.is_alphanumeric());
   if before&&after { return true; }
   from=end;
  }
  false
 })
}
/// Primeira opção da lista: é ela que a prévia usa para simular o gatilho.
pub(crate) fn first_option(pattern:&str)->&str {
 pattern.split(',').map(str::trim).find(|alt|!alt.is_empty()).unwrap_or(pattern.trim())
}
pub fn preview_event(f:&Flow,e:Event)->Event {
 match f.trigger.kind.as_str() {
 "timer"=>crate::timers::event(f,true),
 "voice"=>Event{kind:"voice".into(),user:"streamer".into(),user_id:"local-streamer".into(),role:"broadcaster".into(),..e},
 "command" if !f.trigger.pattern.is_empty()=>{
  let words:Vec<&str>=e.message.split_whitespace().collect();
  let rest:&[&str]=if words.first().is_some_and(|w|w.starts_with('!')){&words[1..]}else{&words[..]};
  let message=std::iter::once(first_option(&f.trigger.pattern)).chain(rest.iter().copied()).collect::<Vec<_>>().join(" ");
  Event{kind:"chat".into(),message,..e}
 },
 "contains" if !f.trigger.pattern.is_empty()=>{
  let alt=first_option(&f.trigger.pattern);
  let message=if e.message.to_lowercase().contains(&alt.to_lowercase()){e.message}
   else if e.message.trim().is_empty(){alt.to_owned()}
   else{format!("{} {}",e.message.trim(),alt)};
  Event{kind:"chat".into(),message,..e}
 },
 // A prévia chama o bot pelo nome antes da fala, como faria um espectador.
 "mention" if !f.trigger.pattern.is_empty()=>{
  let alt=first_option(&f.trigger.pattern);
  let message=if e.message.to_lowercase().contains(&alt.to_lowercase()){e.message}
   else if e.message.trim().is_empty(){alt.to_owned()}
   else{format!("{} {}",alt,e.message.trim())};
  Event{kind:"chat".into(),message,..e}
 },
 kind=>Event{kind:kind.into(),..e},
 }
}
pub fn validate_flow(f:&Flow)->Result<(),String> {
 if f.trigger.kind=="heartRate"&&!f.trigger.pattern.is_empty()&&f.trigger.pattern!="change"{let Some((op,value))=f.trigger.pattern.split_once(':') else{return Err("Batimentos: escolha mudança ou cruzamento de limite".into())};if !["above","below"].contains(&op)||!value.parse::<u16>().is_ok_and(|n|(1..=300).contains(&n)){return Err("Batimentos: limite entre 1 e 300 BPM".into())}}
 if f.trigger.kind=="timer"&&!(30..=86400).contains(&f.timer_seconds){return Err("Timer: escolha de 30 segundos a 24 horas".into())}
 if f.trigger.kind=="timer"{
  if !TIMER_CATEGORIES.contains(&f.timer_category.as_str()){return Err("Timer: escolha uma categoria válida".into())}
  if !TIMER_PRIORITIES.contains(&f.timer_priority.as_str()){return Err("Timer: escolha prioridade baixa, normal ou alta".into())}
  if f.timer_variants.len()>10{return Err("Timer: no máximo 10 respostas alternadas".into())}
  if f.timer_variants.iter().any(|t|t.trim().is_empty()||t.chars().count()>450){return Err("Timer: cada resposta tem de 1 a 450 caracteres".into())}
  if f.timer_min_messages>0&&!(1..=1000).contains(&f.timer_min_messages){return Err("Timer: atividade mínima de 1 a 1000 mensagens".into())}
  if !(60..=3600).contains(&f.timer_window_secs){return Err("Timer: janela de atividade de 1 a 60 minutos".into())}
  if f.timer_max_session>500{return Err("Timer: máximo de 500 disparos por sessão".into())}
  if f.timer_start_delay_secs>86400{return Err("Timer: atraso inicial de até 24 horas".into())}
 }
 if f.counter&&f.trigger.kind!="command"{return Err("O contador individual é exclusivo de comandos".into())}
 if !valid_id(&f.id)||!valid_id(&f.profile_id) {return Err("Identificador inválido".into())}
 if f.name.trim().is_empty()||f.actions.is_empty()||f.actions.len()>64 {return Err("Dê um nome e adicione entre 1 e 64 ações".into())}
 if !["everyone","subscriber","moderator","broadcaster"].contains(&f.trigger.permission.as_str()) {return Err("Permissão inválida".into())}
 if f.trigger.cooldown>86400||f.trigger.user_cooldown>86400{return Err("Cooldown máximo: 24 horas".into())}
 if f.trigger.kind=="command" {let alts:Vec<&str>=f.trigger.pattern.split(',').map(str::trim).filter(|s|!s.is_empty()).collect();if alts.is_empty()||alts.iter().any(|c|!c.starts_with('!')||c.contains(char::is_whitespace)){return Err("Cada comando começa com ! e não tem espaço. Separe variações com vírgula, como !whislist, !whishlist".into())}}
 if f.trigger.kind=="mention" && f.trigger.pattern.trim().is_empty() {return Err("Informe pelo menos um nome do bot, separados por vírgula".into())}
 // Recompensa vinculada guarda o ID estável da Twitch: valor absurdo é recusado
 // aqui, nunca transformado silenciosamente em "Qualquer resgate".
 if f.trigger.kind=="redemption" {
  if f.trigger.pattern.len()>64 {return Err("Resgate: ID da recompensa longo demais".into())}
  if f.trigger.pattern_name.len()>80 {return Err("Resgate: nome da recompensa longo demais".into())}
 }
 if !SEND_TYPES.contains(&f.send_type.as_str()){return Err("Forma de envio inválida".into())}
 if !SEND_COLORS.contains(&f.send_color.as_str()){return Err("Cor do anúncio inválida".into())}
 if f.send_type=="shoutout"&&!needs_message(f){return Err("O destaque de canal usa o texto de uma ação que envia mensagem: escreva ali o canal de destino".into())}
 if !f.audio.is_empty()&&(f.audio.len()>64||f.audio.contains(char::is_whitespace)){return Err("Áudio inválido: escolha um som da biblioteca".into())}
 if !f.audio_volume.is_finite()||!(0.0..=1.0).contains(&f.audio_volume){return Err("Volume do áudio: escolha de 0% a 100%".into())}
 for a in &f.actions {
 if !["chat","ai","ai.generate","memory","webhook","discord","overlay","delay","script","points","tts","variable.set","variable.increment","variable.delete","punish","twitch","obs","wait","condition","voiceFx","followAge","action.ref"].contains(&a.kind.as_str()) {return Err("Tipo de ação inválido".into())}
 if a.kind=="action.ref"&&(!valid_id(&a.target)||!a.condition.is_empty()){return Err("Etapa reutilizável: escolha uma referência válida e configure a condição no original".into())}
 if a.kind=="wait"&&!(1..=3600000).contains(&a.value){return Err("Espera de 1 milissegundo a 1 hora".into())}
 if a.kind=="obs" {
  if !crate::obs::OPS.contains(&a.obs_op.as_str()){return Err("Ação do OBS: escolha uma operação válida".into())}
  if a.obs_target.trim().is_empty()||a.obs_target.chars().count()>200{return Err("Ação do OBS: escolha o alvo".into())}
  if a.obs_scene.chars().count()>200||a.obs_filter.chars().count()>200{return Err("Ação do OBS: cena e filtro com até 200 caracteres".into())}
  if a.obs_op.starts_with("filter_")&&a.obs_filter.trim().is_empty(){return Err("Ação do OBS: escolha o filtro".into())}
  if ["set_text","set_image","set_browser_url"].contains(&a.obs_op.as_str())&&a.text.chars().count()>16000{return Err("Ação do OBS: conteúdo com até 16000 caracteres".into())}
  if ["set_image","set_browser_url"].contains(&a.obs_op.as_str())&&a.text.trim().is_empty(){return Err("Ação do OBS: informe o conteúdo da fonte".into())}
  if a.obs_duration>3600{return Err("Ação do OBS: duração de até 1 hora".into())}
  if a.obs_duration>0&&!crate::obs::temp_ok(&a.obs_op){return Err("Ação do OBS: duração só vale para mutar, volume, mostrar e esconder".into())}
  if a.obs_op=="volume"&&a.text.trim().parse::<f64>().map_or(true,|n|!n.is_finite()||n < -100.0||n > 30.0){return Err("Ação do OBS: volume em dB entre -100 e 30".into())}
  if a.obs_op=="rotate"&&a.text.trim().parse::<f64>().map_or(true,|n|!crate::obs::valid_number("rotate",n)){return Err("Ação do OBS: rotação entre -360 e 360 graus".into())}
 }
 if a.kind=="voiceFx"{
  let effect=if a.target.trim().is_empty(){a.text.trim()}else{a.target.trim()};
  // Voz real do Voicemod (id) ou efeito antigo: o que existe de verdade é
  // conferido na execução, com mensagem do que fazer — a validação aqui só
  // barra vazio e exagero, para não recusar voz nova do Voicemod.
  if effect.is_empty()||effect.len()>64{return Err("Voz: escolha uma voz do Voicemod ou um efeito antigo".into())}
  if a.value>3600{return Err("Voz: duração de até 1 hora (0 = manter até trocar)".into())}
 }
 if a.kind=="condition"{
  if a.cond_var.trim().is_empty()||a.cond_var.chars().count()>120{return Err("Condição: escolha a variável".into())}
  if !crate::variables::COND_OPS.contains(&a.cond_op.as_str()){return Err("Condição: escolha um operador válido".into())}
  if a.cond_value.chars().count()>500{return Err("Condição: valor esperado com até 500 caracteres".into())}
  if !["stop","skip"].contains(&a.cond_false.as_str()){return Err("Condição: no falso, parar o fluxo ou pular a próxima".into())}
  let base=a.cond_var.split("|").next().unwrap_or("").trim();
  if !crate::variables::is_known(base){let hint=crate::variables::suggest_variable(base).map(|v|format!(" Quis dizer {}?",v)).unwrap_or_default();return Err(format!("Condição: variável desconhecida.{hint}"))}
 }
 if a.kind=="ai.generate" {let (scope,name)=crate::variables::target(crate::ai::response_target(a))?;if scope!="local"||name=="aiSuccess"{return Err("Guarde a resposta da IA numa variável local de texto".into())}}
 if a.ai_fallback.chars().count()>500{return Err("A resposta de reserva da IA pode ter no máximo 500 caracteres".into())}
 if a.kind.starts_with("variable."){crate::variables::target(&a.target)?;}
 if a.text.len()>32768 {return Err("Ação muito longa".into())}
 if a.kind=="delay" && !(0..=30000).contains(&a.value) {return Err("Espera máxima: 30 segundos".into())}
 if a.kind=="punish" {
  if !PUNISH_MODES.contains(&a.punish.as_str()){return Err("Punição: escolha silenciar, banir ou avisar".into())}
  if !PUNISH_TARGETS.contains(&a.target.as_str()){return Err("Punição: escolha quem leva a ação, quem enviou, o primeiro argumento ou um sorteado".into())}
  if a.punish=="timeout"&&!(1..=1209600).contains(&a.value){return Err("Punição: duração de 1 segundo a 14 dias".into())}
  if a.text.len()>500{return Err("Punição: o motivo pode ter até 500 caracteres".into())}
 }
 if a.kind=="twitch" {
  if !crate::twitch_ops::OPS.contains(&a.tw_op.as_str()){return Err("Ação na Twitch: escolha uma operação válida".into())}
  if ["timeout","slow"].contains(&a.tw_op.as_str())&&a.value<0{return Err("Ação na Twitch: a duração não pode ser negativa".into())}
  if a.tw_op=="title"&&a.text.chars().count()>140{return Err("Ação na Twitch: o título pode ter até 140 caracteres".into())}
 }
 if !a.ai_anchor.is_empty()&&!ANCHORS.contains(&a.ai_anchor.as_str()){return Err("Ancoragem da IA inválida".into())}
 if !a.ai_length.is_empty()&&!LENGTHS.contains(&a.ai_length.as_str()){return Err("Tamanho da resposta da IA inválido".into())}
 if !a.ai_knowledge.is_empty()&&!["on","off"].contains(&a.ai_knowledge.as_str()){return Err("Base de conhecimento inválida".into())}
 if a.ai_style.len()>600 {return Err("Tom deste bloco muito longo".into())}
 }
 Ok(())
}
#[cfg(test)] mod tests {
 use super::*;
 fn e()->Event {Event{id:"x".into(),profile_id:"p".into(),kind:"chat".into(),user:"ana".into(),user_id:"1".into(),role:"everyone".into(),message:"!oi tudo bem".into(),data:Value::Null,simulated:true,rehearsal:false}}
 #[test] fn command_boundary_and_roles() {
 let mut t=Trigger{kind:"command".into(),pattern:"!oi".into(),..Default::default()};
 assert!(matches(&t,&e()));t.pattern="!o".into();assert!(!matches(&t,&e()));
 t.pattern="!oi".into();t.permission="moderator".into();assert!(!matches(&t,&e()));
 assert!(permitted("moderator","broadcaster"));assert!(!permitted("broadcaster","moderator"));
 }
 #[test] fn gatilho_de_voz_aceita_variacoes_com_virgula() {
  let t=Trigger{kind:"voice".into(),pattern:"troca o jogo, minecraft".into(),..Default::default()};
  let mut v=e();v.kind="voice".into();v.message="troca o jogo para minecraft".into();
  assert!(matches(&t,&v));
  v.message="muda o jogo agora".into();assert!(!matches(&t,&v));
  v.message="poe minecraft ai".into();assert!(matches(&t,&v));
 }
 #[test] fn preview_event_follows_the_trigger() {
  let mut f=Flow{id:"f".into(),profile_id:"p".into(),name:"Minecraft".into(),trigger:Trigger{kind:"timer".into(),pattern:String::new(),..Default::default()},actions:vec![],..Default::default()};
  let t=preview_event(&f,e());
  assert_eq!((t.kind.as_str(),t.user.as_str(),t.user_id.as_str(),t.message.as_str(),t.simulated),("timer","BotLive","","",true));
  f.trigger.kind="command".into();f.trigger.pattern="!minecraft".into();
  let t=preview_event(&f,e());
  assert_eq!((t.kind.as_str(),t.message.as_str()),("chat","!minecraft tudo bem"));
  f.trigger.kind="contains".into();f.trigger.pattern="minecraft".into();
  assert_eq!(preview_event(&f,e()).message,"!oi tudo bem minecraft");
  f.trigger.pattern="minecraft, cs2".into();
  assert_eq!(preview_event(&f,e()).message,"!oi tudo bem minecraft","a prévia usa a primeira opção da lista");
  f.trigger.kind="voice".into();f.trigger.pattern.clear();
  let t=preview_event(&f,e());
  assert_eq!((t.kind.as_str(),t.user_id.as_str(),t.message.as_str()),("voice","local-streamer","!oi tudo bem"));
  f.trigger.kind="follow".into();
  assert_eq!(preview_event(&f,e()).kind,"follow");
 }
 #[test] fn smart_timer_fields_default_and_validate() {
  // Timer antigo, sem os campos novos, herda os padrões e continua válido.
  let old:Flow=serde_json::from_value(serde_json::json!({"id":"00000000-0000-4000-8000-000000000021","profileId":"00000000-0000-4000-8000-000000000022","name":"Agua","enabled":true,"timerSeconds":3180,"trigger":{"kind":"timer"},"actions":[{"kind":"chat","text":"Beba água"}]})).unwrap();
  assert_eq!((old.timer_category.as_str(),old.timer_priority.as_str()),("personalizado","normal"));
  assert!(old.timer_variants.is_empty()&&old.timer_min_messages==0&&old.timer_max_session==0&&old.timer_start_delay_secs==0);
  assert!(validate_flow(&old).is_ok());
  let mut f=old.clone();f.timer_category="hidratacao".into();assert!(validate_flow(&f).is_err());
  f.timer_category="bemestar".into();f.timer_priority="urgente".into();assert!(validate_flow(&f).is_err());
  f.timer_priority="alta".into();assert!(validate_flow(&f).is_ok());
  f.timer_variants=vec!["a".repeat(451)];assert!(validate_flow(&f).is_err());
  f.timer_variants=vec![" ".into()];assert!(validate_flow(&f).is_err());
  f.timer_variants=vec!["Beba água".into(),"Hidrate-se".into()];assert!(validate_flow(&f).is_ok());
  f.timer_min_messages=5;f.timer_window_secs=30;assert!(validate_flow(&f).is_err(),"janela mínima de 60 segundos");
  f.timer_window_secs=900;f.timer_max_session=501;assert!(validate_flow(&f).is_err());
  f.timer_max_session=8;f.timer_start_delay_secs=86401;assert!(validate_flow(&f).is_err());
  f.timer_start_delay_secs=1200;assert!(validate_flow(&f).is_ok());
  assert_eq!(TIMER_CATEGORIES.len(),7);assert_eq!(TIMER_PRIORITIES.len(),3);
 }
 #[test] fn contains_trigger_accepts_a_list_separated_by_commas() {
  let mut t=Trigger{kind:"contains".into(),pattern:"comprei, comprar , gastei".into(),..Default::default()};
  let mut m=e();
  m.message="amigo comprou ontem".into();assert!(!matches(&t,&m),"não precisa colar com o radical");
  m.message="oi eu comprei sim".into();assert!(matches(&t,&m));
  m.message="vou comprar hoje".into();assert!(matches(&t,&m));
  m.message="só conversa por aqui".into();assert!(!matches(&t,&m));
  m.message="agora é pix".into();t.pattern="pix".into();assert!(matches(&t,&m),"sem vírgula continua sendo um trecho só");
  t.pattern.clear();assert!(!matches(&t,&m));
 }
 #[test] fn mention_trigger_waits_for_one_of_the_bot_names() {
  let mut t=Trigger{kind:"mention".into(),pattern:"Arroba, ArrobaSrv, arromba".into(),..Default::default()};
  let mut m=e();
  m.message="Arroba, chega aí".into();assert!(matches(&t,&m));
  m.message="@arrobasrv bora jogar".into();assert!(matches(&t,&m),"maiúsculas e arroba do Twitter não atrapalham");
  m.message="ArrobaSrv mandou salve".into();assert!(matches(&t,&m));
  m.message="que arrombado, hein".into();assert!(!matches(&t,&m),"só palavra inteira: arromba não entra em arrombado");
  m.message="só conversa por aqui".into();assert!(!matches(&t,&m));
  t.pattern.clear();assert!(!matches(&t,&m),"lista vazia não dispara nada");
  t.pattern="arromba".into();m.kind="follow".into();assert!(!matches(&t,&m),"só mensagem de chat");
 }
 #[test] fn mention_preview_calls_the_bot_and_the_flow_needs_a_name() {
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"Salve".into(),trigger:Trigger{kind:"mention".into(),pattern:"Arroba, arromba".into(),..Default::default()},actions:vec![Action{kind:"chat".into(),text:"Oi!".into(),target:String::new(),value:0,condition:String::new(),..Default::default()}],..Default::default()};
  assert!(validate_flow(&f).is_ok());
  assert_eq!(preview_event(&f,e()).message,"Arroba !oi tudo bem","a prévia já começa chamando o bot");
  f.trigger.pattern.clear();assert_eq!(validate_flow(&f).unwrap_err(),"Informe pelo menos um nome do bot, separados por vírgula");
 }
 #[test] fn delivery_type_color_and_flow_audio_rules() {
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"ifood".into(),trigger:Trigger{kind:"command".into(),pattern:"!ifood".into(),..Default::default()},actions:vec![Action{kind:"chat".into(),text:"Bora".into(),target:String::new(),value:0,condition:String::new(),..Default::default()}],..Default::default()};
  assert!(validate_flow(&f).is_ok());
  f.send_type="announce".into();f.send_color="purple".into();assert!(validate_flow(&f).is_ok());
  f.send_type="letras".into();assert!(validate_flow(&f).is_err());
  f.send_type="pin".into();f.send_color="vermelho".into();assert!(validate_flow(&f).is_err());
  f.send_color="primary".into();f.audio="audio com espaco".into();assert!(validate_flow(&f).is_err());
  f.audio=uuid::Uuid::new_v4().to_string();f.audio_volume=1.5;assert!(validate_flow(&f).is_err());
  f.audio_volume=0.8;assert!(validate_flow(&f).is_ok());
 // Responder a quem enviou entra como um campo a mais: fluxos salvos antes continuam válidos.
 let mut saved=serde_json::to_value(&f).unwrap();saved.as_object_mut().unwrap().remove("replyTo");
 let back:Flow=serde_json::from_value(saved).unwrap();assert!(!back.reply_to);
 f.reply_to=true;assert!(validate_flow(&f).is_ok());
 let round:Flow=serde_json::from_value(serde_json::to_value(&f).unwrap()).unwrap();assert!(round.reply_to);
 f.reply_to=false;
  f.send_type="shoutout".into();f.actions.clear();assert!(validate_flow(&f).is_err());
  f.actions.push(Action{kind:"chat".into(),text:"outrocanal".into(),target:String::new(),value:0,condition:String::new(),..Default::default()});
  assert!(validate_flow(&f).is_ok());
  assert_eq!(SEND_TYPES,["chat","announce","pin","shoutout"]);
 }
 #[test] fn action_controls_override_or_inherit_the_profile() {
  let mut ai=AiConfig::default();let mut a=Action::default();
  assert_eq!(a.anchor(&ai),"all");assert_eq!(a.length(&ai),"");assert!(a.knowledge(&ai));assert!(!a.no_repeat(&ai));
  ai.anchor="fixed".into();ai.answer_length="short".into();ai.knowledge=false;ai.no_repeat=true;
  assert_eq!(a.anchor(&ai),"fixed");assert_eq!(a.length(&ai),"short");assert!(!a.knowledge(&ai));assert!(a.no_repeat(&ai));
  a.ai_anchor="message".into();a.ai_length="free".into();a.ai_knowledge="on".into();a.ai_no_repeat=Some(false);
  assert_eq!(a.anchor(&ai),"message");assert_eq!(a.length(&ai),"free");assert!(a.knowledge(&ai));assert!(!a.no_repeat(&ai));
  assert_eq!(ANCHORS,["all","message","chat","fixed"]);
  assert_eq!(LENGTHS,["short","medium","free"]);
  assert_eq!(KNOWLEDGE_DEPTHS,["light","standard","full"]);
 }
 #[test] fn command_trigger_accepts_variations_separated_by_commas() {
  let mut t=Trigger{kind:"command".into(),pattern:"!whislist, !whishlist, !wishlist".into(),..Default::default()};
  let mut m=e();
  m.message="!whislist por favor".into();assert!(matches(&t,&m));
  m.message="!WHISHLIST".into();assert!(matches(&t,&m),"maiúsculas não atrapalham");
  m.message="!whishlist oloco".into();assert!(matches(&t,&m),"quem erra também dispara");
  m.message="!wishlist".into();assert!(matches(&t,&m));
  m.message="whishlist sem exclamação".into();assert!(!matches(&t,&m),"precisa ser a primeira palavra");
  m.message="!whisli".into();assert!(!matches(&t,&m),"trecho do comando não vale");
  m.kind="follow".into();assert!(!matches(&t,&m),"só mensagem de chat");
  t.pattern.clear();m.kind="chat".into();assert!(!matches(&t,&m),"lista vazia não dispara nada");
  t.pattern="!whislist, , !wishlist".into();m.message="!whislist".into();assert!(matches(&t,&m),"opção vazia no meio é ignorada");
 }
 #[test] fn obs_action_validates_op_target_and_temp() {
  let a=Action{kind:"obs".into(),obs_op:"mute".into(),obs_target:"Mic".into(),..Default::default()};
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"OBS".into(),trigger:Trigger{kind:"command".into(),pattern:"!x".into(),..Default::default()},actions:vec![a.clone()],..Default::default()};
  assert!(validate_flow(&f).is_ok());
  f.actions[0].obs_op="explodir".into();assert!(validate_flow(&f).is_err());
  f.actions[0].obs_op="scene".into();f.actions[0].obs_target=" ".into();assert!(validate_flow(&f).is_err());
  f.actions[0].obs_target="Jogo".into();f.actions[0].obs_duration=1;assert!(validate_flow(&f).is_err(),"cena não aceita duração");
  f.actions[0].obs_duration=0;assert!(validate_flow(&f).is_ok());
  f.actions[0].obs_op="volume".into();f.actions[0].text="alto".into();assert!(validate_flow(&f).is_err());
  f.actions[0].text="-6.5".into();assert!(validate_flow(&f).is_ok());
 }
 #[test] fn condition_steps_validate_variable_operator_and_exit() {
  let good=Action{kind:"condition".into(),cond_var:"reward.cost".into(),cond_op:"greater_or_equal".into(),cond_value:"5000".into(),cond_false:"stop".into(),..Default::default()};
  assert!(validate_flow(&Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"C".into(),trigger:Trigger{kind:"command".into(),pattern:"!c".into(),..Default::default()},actions:vec![good.clone()],..Default::default()}).is_ok());
  let mut bad=good.clone();bad.cond_op="quase".into();
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"C".into(),trigger:Trigger{kind:"command".into(),pattern:"!c".into(),..Default::default()},actions:vec![bad],..Default::default()};
  assert!(validate_flow(&f).is_err());
  assert!(!crate::variables::COND_OPS.contains(&"quase"),"a lista rejeita quase");
  assert!(crate::variables::COND_OPS.contains(&"equals"));
  assert_eq!(f.actions[0].cond_op.as_str(),"quase","o campo chega na validação");
   f.actions[0].cond_op="equals".into();f.actions[0].cond_var="rewar.cost".into();
  let err=validate_flow(&f).unwrap_err();assert!(err.contains("reward.cost"),"sugere o nome certo: {err}");
  f.actions[0].cond_var="reward.cost".into();f.actions[0].cond_false="voltar".into();
  assert!(validate_flow(&f).is_err());
 }
 #[test] fn voice_action_validates_name_and_duration() {
  let a=Action{kind:"voiceFx".into(),target:"fina".into(),value:10,..Default::default()};
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"Voz".into(),trigger:Trigger{kind:"redemption".into(),pattern:"reward-id".into(),..Default::default()},actions:vec![a.clone()],..Default::default()};
  assert!(validate_flow(&f).is_ok());
  f.actions[0].target="voice-robot-1234".into();assert!(validate_flow(&f).is_ok(),"voz real do Voicemod (id) passa; a existência é conferida na execução");
  f.actions[0].target="".into();assert!(validate_flow(&f).is_err(),"sem voz escolhida não passa");
  f.actions[0].target="x".repeat(65);assert!(validate_flow(&f).is_err(),"id longo demais é recusado");
  f.actions[0].target="normal".into();assert!(validate_flow(&f).is_ok(),"normal é aceito (volta ao Pass)");
  f.actions[0].target="fina".into();f.actions[0].value=3601;assert!(validate_flow(&f).is_err(),"duração acima de 1 hora é recusada");
  f.actions[0].value=0;assert!(validate_flow(&f).is_ok(),"0 = manter até a próxima troca");
  assert!(crate::voice_fx::EFFECTS.contains(&"engracada"),"a lista embutida tem a voz engraçada");
 }
 #[test] fn wait_steps_validate_range_and_default_on() {
  let a=Action{kind:"wait".into(),value:3000,..Default::default()};
  assert!(a.enabled,"etapa nasce ligada");
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"W".into(),trigger:Trigger{kind:"command".into(),pattern:"!w".into(),..Default::default()},actions:vec![a],..Default::default()};
  assert!(validate_flow(&f).is_ok());
  f.actions[0].value=0;assert!(validate_flow(&f).is_err());
  f.actions[0].value=3600001;assert!(validate_flow(&f).is_err());
  f.actions[0].value=300000;assert!(validate_flow(&f).is_ok(),"5 minutos cabem");
  let old:Action=serde_json::from_value(serde_json::json!({"kind":"chat","text":"oi"})).unwrap();
  assert!(old.enabled,"fluxo antigo continua ligado");
 }
 #[test] fn command_variations_and_punish_rules_are_validated() {
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"Lista".into(),trigger:Trigger{kind:"command".into(),pattern:"!whislist, !whishlist".into(),..Default::default()},actions:vec![Action{kind:"chat".into(),text:"Pronto".into(),target:String::new(),value:0,condition:String::new(),..Default::default()}],..Default::default()};
  assert!(validate_flow(&f).is_ok());
  f.trigger.pattern="!whislist, whishlist".into();
  assert!(validate_flow(&f).is_err(),"cada opção começa com !");
  f.trigger.pattern="!whis list".into();
  assert!(validate_flow(&f).is_err(),"nenhuma opção tem espaço");
  f.trigger.pattern="whislist".into();
  assert!(validate_flow(&f).is_err(),"sem exclamação não é comando");
  f.trigger.pattern="!whislist, !whishlist".into();
  f.actions=vec![Action{kind:"punish".into(),text:"Regras da comunidade".into(),target:"sender".into(),value:60,condition:String::new(),punish:"timeout".into(),..Default::default()}];
  assert!(validate_flow(&f).is_ok());
  f.actions[0].punish="mute".into();assert_eq!(validate_flow(&f).unwrap_err(),"Punição: escolha silenciar, banir ou avisar");
  f.actions[0].punish="timeout".into();f.actions[0].value=0;assert_eq!(validate_flow(&f).unwrap_err(),"Punição: duração de 1 segundo a 14 dias");
  f.actions[0].value=1209601;assert!(validate_flow(&f).is_err());
  f.actions[0].value=1209600;assert!(validate_flow(&f).is_ok(),"14 dias cabe");
  f.actions[0].target="qualquer".into();assert_eq!(validate_flow(&f).unwrap_err(),"Punição: escolha quem leva a ação, quem enviou, o primeiro argumento ou um sorteado");
  f.actions[0].target="random".into();assert!(validate_flow(&f).is_ok(),"sorteado no chat vale");
  f.actions[0].target="first".into();f.actions[0].punish="ban".into();f.actions[0].value=0;
  assert!(validate_flow(&f).is_ok(),"ban e aviso não usam duração");
  assert_eq!(PUNISH_MODES,["timeout","ban","warn"]);
  assert_eq!(PUNISH_TARGETS,["sender","first","random"]);
  // Ações salvas antes da punição existir continuam recebendo o campo vazio.
  let mut saved=serde_json::to_value(&f.actions[0]).unwrap();saved.as_object_mut().unwrap().remove("punish");
  let back:Action=serde_json::from_value(saved).unwrap();assert_eq!(back.punish,"");
 }
 /// Valor absurdo no vínculo é recusado — nunca vira "Qualquer resgate" no chute.
 #[test] fn recompensa_vinculada_valida_sem_mudar_o_vinculo(){
  let mut f=Flow{id:uuid::Uuid::new_v4().to_string(),profile_id:uuid::Uuid::new_v4().to_string(),name:"R".into(),trigger:Trigger{kind:"redemption".into(),pattern:"reward-a".into(),pattern_name:"Voz A".into(),..Default::default()},actions:vec![Action{kind:"overlay".into(),text:"ok".into(),..Default::default()}],..Default::default()};
  assert!(validate_flow(&f).is_ok(),"vínculo com ID curto e nome curto salva");
  f.trigger.pattern="x".repeat(65);assert!(validate_flow(&f).is_err(),"ID de recompensa longo demais é recusado");
  f.trigger.pattern="reward-a".into();f.trigger.pattern_name="n".repeat(81);assert!(validate_flow(&f).is_err(),"nome de recompensa longo demais é recusado");
  f.trigger.pattern="".into();f.trigger.pattern_name="".into();assert!(validate_flow(&f).is_ok(),"'Qualquer resgate' explícito continua válido");
 }
 #[test] fn redemption_matches_by_reward_id() {
  let t=Trigger{kind:"redemption".into(),pattern:"".into(),..Default::default()};
  let e=Event{id:"1".into(),profile_id:"p".into(),kind:"redemption".into(),user:"Ana".into(),user_id:"77".into(),role:"everyone".into(),message:String::new(),data:serde_json::json!({"reward":{"id":"abc","title":"Mute","cost":5000}}),simulated:false,rehearsal:false};
  assert!(matches(&t,&e),"padrão vazio vale qualquer resgate");
  let one=Trigger{pattern:"abc".into(),..t.clone()};
  assert!(matches(&one,&e));
  let other=Trigger{pattern:"xyz".into(),..t.clone()};
  assert!(!matches(&other,&e),"outra recompensa não dispara");
  let chat=Event{kind:"chat".into(),..e.clone()};
  assert!(!matches(&one,&chat));
 }
}
