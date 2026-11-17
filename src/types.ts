export type AIConfig={provider:'ollama'|'openai'|'anthropic';endpoint:string;model:string;personality:string;temperature:number;fallback:string;remember:boolean;learnFacts:boolean;knowledge:boolean;knowledgeNicho:string;knowledgeDepth:string;knowledgeOff:string[];knowledgeSource:string;anchor:string;answerLength:string;noRepeat:boolean};
export type Profile={id:string;name:string;platform:'twitch'|'youtube'|'kick';channel:string;channelId:string;botId:string;clientId:string;blocklist:string[];topics:string[];editors:string[];thirdParty:boolean;ai:AIConfig;modules:Record<string,boolean>};
export type Trigger={kind:string;pattern:string;permission:string;cooldown:number;userCooldown:number;patternName?:string};
export type Action={kind:string;text:string;target:string;value:number;condition:string;condVar?:string;condOp?:string;condValue?:string;condFalse?:string;enabled?:boolean;punish?:string;twOp?:string;obsOp?:string;obsTarget?:string;obsScene?:string;obsFilter?:string;obsDuration?:number;aiAnchor:string;aiKnowledge:string;aiLength:string;aiStyle:string;aiNoRepeat:boolean|null;aiFallback?:string};
export type KnowledgeEntry={path:string;category:string;file:string;title:string;kind:string;size:number};
export type Flow={counter?:boolean;timerSeconds?:number;timerCategory?:string;timerPriority?:string;timerVariants?:string[];timerMinMessages?:number;timerWindowSecs?:number;timerMaxSession?:number;timerStartDelaySecs?:number;audio?:string;audioVolume?:number;sendType?:string;sendColor?:string;replyTo?:boolean;fnId?:string;fnVersion?:number;id:string;profileId:string;name:string;enabled:boolean;trigger:Trigger;actions:Action[];layout?:unknown};
export type Activity={id:number;profileId:string;timestamp:string;kind:string;message:string;status:string};
export type Note={path:string;content:string};
export type Preset={id:string;format:string;version:number;name:string;kind:string;tags:string[];data:Record<string,unknown>};
export type Snapshot={profiles:Profile[];logs:Activity[];statuses:Record<string,string>;theme:string|null;accent?:string|null;apiPort:number;dataDir:string};
export type Community={balances:Record<string,number>;names:Record<string,string>;queue:string[];songs:{user:string;url:string}[];raffle:{open:boolean;keyword:string;price:number;entries:Record<string,number>;winner:string};prediction:{open:boolean;title:string;options:string[];bets:Record<string,[number,number]>;result:number|null};shop:{id:string;name:string;cost:number;stock:number}[];redemptions:{user:string;item:string;at:number}[];trivia:{open?:boolean;question?:string}};
export const newProfile=():Profile=>({id:crypto.randomUUID(),name:'',platform:'twitch',channel:'',channelId:'',botId:'',clientId:'',blocklist:[],topics:[],editors:[],thirdParty:false,ai:{provider:'ollama',endpoint:'http://localhost:11434',model:'',personality:'Você é um bot amigável de uma comunidade de live. Responda em português, brevemente e com respeito.',temperature:0.7,fallback:'',remember:false,learnFacts:false,knowledge:true,knowledgeNicho:'',knowledgeDepth:'standard',knowledgeOff:[],knowledgeSource:'',anchor:'',answerLength:'',noRepeat:false},modules:{}});
export const newAction=(kind='chat'):Action=>({kind,text:kind==='chat'?'Olá, {{user}}! Bem-vindo ao canal.':'',target:kind==='punish'?'sender':kind==='memory'?'usuarios/{{user}}.md':'',value:kind==='delay'?1000:kind==='punish'?60:kind==='twitch'?60:kind==='voiceFx'?15:0,condition:'',punish:kind==='punish'?'timeout':'',twOp:kind==='twitch'?'game':'',obsOp:kind==='obs'?'mute':'',obsTarget:'',obsDuration:0,aiAnchor:'',aiKnowledge:'',aiLength:'',aiStyle:'',aiNoRepeat:null});
export const twOps:Record<string,string>={game:'Trocar categoria do canal (setgame)',title:'Trocar título da live (settitle)',timeout:'Silenciar por um tempo (timeout)',ban:'Banir',unban:'Desbanir',warn:'Avisar',vip:'Dar VIP',unvip:'Tirar VIP',slow:'Modo lento (slowmode)',slowoff:'Desligar modo lento',followers:'Só seguidores',followersoff:'Liberar seguidores',subsonly:'Só assinantes',subsonlyoff:'Liberar assinantes',emoteonly:'Só emotes',emoteonlyoff:'Liberar emotes',shoutout:'Destaque de canal (shoutout)',mention:'Responder marcando @usuário',clip:'Criar clipe da live (clip)'};
export const newFlow=(profileId:string):Flow=>({id:crypto.randomUUID(),profileId,name:'Boas-vindas',enabled:true,audio:'',audioVolume:1,sendType:'chat',sendColor:'primary',trigger:{kind:'command',pattern:'!oi',permission:'everyone',cooldown:5,userCooldown:15},actions:[newAction()]});
export const platforms={twitch:'Twitch',youtube:'YouTube',kick:'Kick'};
export const actions:Record<string,string>={chat:'Enviar mensagem','action.ref':'Etapa reutilizável',ai:'Responder com IA','ai.generate':'Gerar resposta da IA (variável)',followAge:'Consultar tempo de follow',punish:'Punir na Twitch',twitch:'Ação na Twitch',obs:'Ação no OBS',voiceFx:'Mudar minha voz',memory:'Registrar memória',delay:'Esperar',wait:'Aguardar',condition:'Condição',overlay:'Atualizar overlay',webhook:'Chamar webhook',discord:'Enviar ao Discord',tts:'Ler em voz alta',points:'Ajustar pontos',script:'Executar script Rhai','variable.set':'Definir variável','variable.increment':'Incrementar variável','variable.delete':'Apagar variável'};
/** Efeitos internos antigos do motor de voz (preservados para migração). O nome é o mesmo que o backend aceita (voice_fx.rs). */
export const voiceEffects:Record<string,string>={normal:'Voz normal (sem efeito)',fina:'Voz fina',grossa:'Voz grossa',robo:'Robô',engracada:'Engraçada',eco:'Eco'};
export const condOps:Record<string,string>={equals:'Igual a',not_equals:'Diferente de',greater_than:'Maior que',greater_or_equal:'Maior ou igual a',less_than:'Menor que',less_or_equal:'Menor ou igual a',contains:'Contém',not_contains:'Não contém',is_empty:'Está vazio',is_not_empty:'Não está vazio'};
export const condFalse:Record<string,string>={stop:'Parar o fluxo',skip:'Pular a próxima etapa'};
export const punishModes:Record<string,string>={timeout:'Silenciar por um tempo',ban:'Banir',warn:'Avisar'};
export const punishTargets:Record<string,string>={sender:'Quem enviou a mensagem',first:'Primeiro argumento do comando',random:'Sorteado no chat'};
export const triggers:Record<string,string>={timer:'Timer periódico',command:'Comando de chat',contains:'Mensagem contém',mention:'Chamada pelo nome do bot',chat:'Toda mensagem',follow:'Novo seguidor',subscription:'Nova inscrição',resub:'Nova re-inscrição',gift:'Sub de presente',cheer:'Bits / Super Chat',raid:'Raid',redemption:'Resgate de pontos',custom:'Evento externo',heartRate:'Batimentos cardíacos',voice:'Comando de voz'};
export const sendTypes:Record<string,string>={chat:'Mensagem normal',announce:'Anúncio',pin:'Mensagem fixada',shoutout:'Destaque de canal'};
export const sendColors:Record<string,string>={primary:'Cor do canal',blue:'Azul',green:'Verde',orange:'Laranja',purple:'Roxo'};
export const aiAnchors:Record<string,string>={all:'Mensagem atual e chat',message:'Só a mensagem atual',chat:'Só o assunto do chat',fixed:'Só a instrução fixa'};
export const aiLengths:Record<string,string>={short:'Uma frase',medium:'Até 300 caracteres',free:'Até 450 caracteres'};
export const knowledgeDepths:Record<string,string>={light:'Leve · 5 mil',standard:'Padrão · 13 mil',full:'Completa · 20 mil'};

export const newTimer=(profileId:string):Flow=>({...newFlow(profileId),name:'Lembrete',timerSeconds:600,timerCategory:'personalizado',timerPriority:'normal',timerVariants:[],timerMinMessages:0,timerWindowSecs:900,timerMaxSession:0,timerStartDelaySecs:0,counter:false,trigger:{kind:'timer',pattern:'',permission:'everyone',cooldown:0,userCooldown:0},actions:[{...newAction(),text:'Participe da nossa comunidade!'}]});
export const timerCategories:Record<string,string>={interacao:'Interação',comunidade:'Comunidade',divulgacao:'Divulgação',monetizacao:'Monetização',informacao:'Informação',bemestar:'Bem-estar',personalizado:'Personalizado'};
export const timerPriorities:Record<string,string>={baixa:'Baixa',normal:'Normal',alta:'Alta'};
/** Intervalos aparecem em minutos na tela e continuam em segundos no armazenamento e nas APIs. */
export const secondsToMinutes=(s:number)=>{const m=(Number(s)||0)/60;return String(Math.round(m*100)/100)};
/** Duração legível para tabelas e resumos: "5 s", "15 min", "1 h", "1 h 30 min". */
export const fmtDuration=(s:number):string=>{
 const total=Math.max(0,Math.round(Number(s)||0));
 if(total<60)return `${total} s`;
 const h=Math.floor(total/3600),m=Math.round((total%3600)/60);
 if(h&&m)return `${h} h ${m} min`;
 if(h)return `${h} h`;
 return `${m} min`;
};
/** Hora legível de um registro; nunca mostra "Invalid Date" para dado antigo. */
export const fmtTime=(iso:unknown):string=>{
 const d=new Date(String(iso??''));
 return isNaN(d.getTime())?'—':d.toLocaleTimeString('pt-BR',{hour:'2-digit',minute:'2-digit',second:'2-digit'});
};
export const minutesToSeconds=(m:number)=>Math.max(0,Math.round((Number(m)||0)*60));
