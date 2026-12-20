import type {Page} from '@playwright/test';
import {tmpdir} from 'os';
import {join} from 'path';

/** Pasta de saída fora do repositório: nenhum artefato de teste é versionado. */
export const OUT=join(tmpdir(),'botlive-ux');

export const profile={id:'p1',name:'Canal de teste',platform:'twitch',channel:'cactus',channelId:'1',botId:'',clientId:'',blocklist:[],topics:[],editors:[],ai:{},modules:{}};

const act=(kind:string,text='',extra:Record<string,unknown>={})=>({kind,text,target:'',value:0,condition:'',aiAnchor:'',aiKnowledge:'',aiLength:'',aiStyle:'',aiNoRepeat:null,...extra});

export const flows=[
 {id:'f1',profileId:'p1',name:'Boas-vindas',enabled:true,audio:'',audioVolume:1,sendType:'chat',sendColor:'primary',counter:false,
  trigger:{kind:'command',pattern:'!bemvindo',permission:'everyone',cooldown:5,userCooldown:15},
  actions:[act('chat','Olá {{viewer.name}}'),act('delay',''),act('punish','',{punish:'timeout'})]},
 {id:'f2',profileId:'p1',name:'Alerta da live com um nome bem longo para forçar corte de texto',enabled:false,audio:'',audioVolume:1,sendType:'chat',sendColor:'primary',counter:false,
  trigger:{kind:'contains',pattern:'!alerta, !alerta2, !alerta3',permission:'moderator',cooldown:60,userCooldown:120},
  actions:[act('condition','',{condVar:'reward.cost',condOp:'greater_or_equal',condValue:'100',condFalse:'stop'}),act('chat','Oi {{viewer.name}}'),act('overlay','Aparece na OBS')]}
];

export const NAV=['Visão geral','Perfis de bot','Discord','Rótulos OBS','Comandos','Timers','Respostas','Sons de Live','Contadores','Automações','OBS Studio','Áudio no OBS','Voicemod','Spotify','Meta','Alertas','Chat no OBS','Assistente','Memórias','Comunidade','Biblioteca de presets','Histórico','Estatísticas'];

const LOGS=[
 {id:'l1',profileId:'p1',kind:'run',message:'Execução concluída com sucesso no fluxo de boas-vindas',status:'success',timestamp:'2026-10-07T10:00:00Z'},
 {id:'l2',profileId:'p1',kind:'obs',message:'Fonte mutada',status:'info',timestamp:'2026-10-07T09:00:00Z'},
 {id:'l3',profileId:'p1',kind:'obs',message:'Não foi possível alcançar o OBS em ws://127.0.0.1:4455. Abra o OBS e ative o WebSocket do OBS em Ferramentas.',status:'error',timestamp:'2026-10-07T08:00:00Z'}
];

/** Forma padrão que o backend devolve para `community` (struct Community). */
export const community={
 lastChat:0,lastTrivia:0,
 balances:{u1:1240,u2:980,u3:640},
 names:{u1:'ana_gamer',u2:'pedro_dev',u3:'lulu_oficial'},
 queue:['u1','u2'],
 songs:[{user:'u1',url:'https://www.youtube.com/watch?v=dQw4w9WgXcQ'}],
 raffle:{open:false,keyword:'',price:0,entries:{},weights:{},winner:''},
 prediction:{open:false,title:'',options:[],bets:{},result:null},
 shop:[
  {id:'i1',name:'Escolher o próximo desafio',cost:100,stock:10},
  {id:'i2',name:'Mensagem em destaque com um nome bem comprido para testar o corte',cost:50,stock:3},
  {id:'i3',name:'Jogar com o streamer',cost:200,stock:10}
 ],
 redemptions:[{user:'ana_gamer',item:'Mensagem em destaque'}],
 lastEarned:{},gameAt:{},trivia:null,duel:null,bingo:null
};

/** Forma padrão que o backend devolve para `stats`. */
export const stats={
 messages:1248,actions:312,followers:17,
 hours:[{hour:'18:00',count:42},{hour:'19:00',count:88},{hour:'20:00',count:120}],
 commands:[{name:'!pontos',count:64},{name:'!so',count:31},{name:'!bemvindo',count:22}]
};

export async function mock(page:Page){
 await page.addInitScript(arg=>{
  const w=window as unknown as Record<string,unknown>;
  const st={ops:[] as string[],unknown:[] as string[]};
  w.__ux=st;
  const lists=['logs','flows','presets','notes','knowledge.list','command.counters','backup.list','variables.list','twitch.rewards','labels.list','notes.list','timers','commands','counters','sounds','phrases'];
  Object.assign(w,{isTauri:true,
   __TAURI_EVENT_PLUGIN_INTERNALS__:{registerListener:()=>{},unregisterListener:()=>{}},
   __TAURI_INTERNALS__:{transformCallback:()=>1,unregisterCallback:()=>{},
    invoke:async(cmd:string,payload:{op:string;args?:Record<string,unknown>})=>{
     if(cmd!=='rpc')return 1;
     const op=payload.op;st.ops.push(op);
     switch(op){
      case 'snapshot':return {profiles:[arg.profile],logs:arg.logs,statuses:{p1:'connected'},theme:'dark',accent:'',apiPort:0,dataDir:'C:/dados'};
      case 'flows':return arg.flows;
      case 'twitch.identity':return null;
      case 'heartRate.pulsoid.get':return {hasToken:false};
      case 'heartRate.links':return {};
      case 'actionLibrary.list':return [];
      case 'dashboard.get':return {platform:{state:'unconfigured',data:null,error:'Autorize a conta do canal em Perfis'},local:{session:{},messagesPerMinute:0,activeChatters:0,observedAt:Date.now()/1000}};
      case 'dashboard.obs':return {state:'unconfigured',data:null,error:'Integração OBS desligada'};
      case 'liveConsole.get':return {channel:'offline',audio:{clients:0},voice:{phase:'off',restorePending:false,testActive:false},voiceQueue:{activeName:null,waiting:0,pendingRestore:false},obs:{temporary:0,pendingRestore:0},running:0,issues:0};
      case 'command.counters':return {c:{v:12}};
      case 'assistant.settings.get':{const settings={name:'Arroba',aliases:'',personality:arg.profile.ai?.personality||'',spokenReplies:true,naturalAi:false,voice:'',rate:1,limit:300,microphoneEnabled:arg.profile.modules?.voice===true,ttsEnabled:arg.profile.modules?.tts===true};return {settings,revision:JSON.stringify(settings)}};
      case 'assistant.settings.save':return {settings:payload.args?.settings,revision:JSON.stringify(payload.args?.settings)};
      case 'tts.voices':return [];
      case 'module.config.get':return {};
      case 'spotify.get':return {config:{},connected:false,now:null,overlay:{token:'preview-token',port:9876,url:'http://127.0.0.1:9876/overlay#token=preview-token&profile=p1'}};
      case 'settings.get':return {theme:'dark',apiPort:0,apiToken:'',updateEndpoint:'',updatePublicKey:'',autoUpdate:false};
      case 'backup.get':return {enabled:false,folder:'',keep:7};
      case 'backup.list':return [];
      case 'presets':return [];
      case 'logs':return arg.logs;
      case 'stats':return arg.stats;
      case 'community':return arg.community;
      case 'obs.get':return {config:{enabled:false,host:'127.0.0.1',port:4455},hasPassword:false};
      case 'obs.status':return null;
      case 'obs.discover':return null;
      case 'obs.targets':return {current:'Jogo',scenes:['Jogo','Intervalo'],groups:['Grupo de alertas'],inputs:[{inputName:'Microfone',inputKind:'wasapi_input_capture'},{inputName:'Texto da live',inputKind:'text_gdiplus_v2'},{inputName:'Imagem do resgate',inputKind:'image_source'},{inputName:'Página da live',inputKind:'browser_source'}],sources:[{sourceName:'Texto da live'},{sourceName:'Imagem do resgate'},{sourceName:'Página da live'}]};
      case 'obs.filters':return {filters:[{name:'Cor',enabled:false},{name:'Recorte',enabled:true}]};
      case 'voiceFx.get':return {phase:'off',message:'Prévia no navegador: a voz ao vivo só existe no aplicativo desktop.',input:'',output:'',gate_db:-45};
      case 'voiceFx.devices':return {inputs:[{name:'Microfone (Realtek)',default:true}],outputs:[{name:'CABLE Input (VB-Audio Virtual Cable)',default:true}]};
      case 'voiceFx.selection':return {input:'Microfone (Realtek)',output:'CABLE Input (VB-Audio Virtual Cable)',gateDb:-45};
      case 'voicemod.get':return {status:{phase:'connected',message:'Conectado nesta máquina',port:59129,voices:[{voiceID:'robot',name:'Robô'},{voiceID:'alien',name:'Alien'}],currentVoice:'nofx',currentName:'Efeito desligado',voiceChanger:true,hearMyself:false,license:'Pro',attempts:1},test:{active:false,phase:'',voiceId:'',voiceName:'',seconds:10,remainingMs:0,interrupted:false,manual:false},outcome:{kind:'',detail:''},defaultSecs:10,minSecs:5,maxSecs:60,hasKey:true,keyLen:24};
      case 'voiceResgate.get':return {queue:{active:null,upcoming:[],last:'',lastKind:'',pendingRestore:false,busy:false},config:{enabled:false,queueLimit:3,bindings:[],legacyMap:{},obsChecked:false}};
      case 'twitch.rewards':return {channel:'cactus',rewards:[{id:'r1',title:'Voz de robô',cost:100,enabled:true}]};
      case 'voice.status':return {listening:false,error:'',port:0};
      case 'secret.status':return {ai:false,bot:false,channel:false};
      case 'discord.status':return {online:false};
      case 'access.status':return {user:'owner',enabled:false};
      case 'labels.list':return [];
      case 'chatExtras.get':return {config:{presenceEnabled:false,audioDeviceId:'',repliesEnabled:true,soundsEnabled:true,replies:[],people:[]},assets:[{id:'txt1',kind:'txt',name:'respostas.txt'},{id:'snd1',kind:'sound',name:'ping.wav'}]};
      case 'alerts.get':return {config:null,sounds:[{id:'s1',name:'jingle.wav'}],overlay:{token:'preview-token',port:9876,url:'http://127.0.0.1:9876/overlay#token=preview-token&profile=p1'}};
      // Contrato do backend: sem profileId as ops do livepix falham (bug da 0.7.1
      // travava o endereço da Meta no "Gerando…" justamente por não passar o id).
      case 'livepix.design_get':
      case 'livepix.overlay_info':{
       if(!((payload.args as Record<string,unknown>)||{}).profileId)throw new Error('Perfil não encontrado');
       return op==='livepix.design_get'
        ?{template:'clean',layout:'bar',align:'center',valign:'bottom',width:80,font:'Segoe UI',fontSize:18,fontWeight:700,animate:false,celebrate:true,soundDonate:'',soundCelebrate:''}
        :{token:'goal-token',port:9876,url:'http://127.0.0.1:9876/overlay#token=goal-token&profile=p1'};
      }
      case 'livepix.simulate':{
       const a=(payload.args as Record<string,unknown>)||{};
       if(!a.profileId)throw new Error('Perfil não encontrado');
       const celebrate=a.mode==='celebrate';
       return {fired:true,current:celebrate?50000:8500,target:50000,celebrate};
      }
      case 'alerts.test':return {kind:String((payload.args as Record<string,unknown>)?.kind||'follow'),vars:{name:'NovoSeguidor',amount:1,months:1,tier:'TIER 1',message:''}};
      case 'chat.get':return {config:null,overlay:{token:'preview-token',port:9876,url:'http://127.0.0.1:9876/overlay#token=preview-token&profile=p1'}};
      // Saída única (0.11.0): endereço da fonte + quantas fontes do OBS estão
      // conectadas. Sem aparelho de Windows nenhum.
      case 'audio.get':return {url:'http://127.0.0.1:9876/audio#token=preview-token&profile=p1',clients:0,claimed:false};
      case 'update.check':return {available:false};
      default:st.unknown.push(op);return lists.includes(op)?[]:null;
     }
    }}} as unknown as void);
 },{profile:profile,flows:flows,logs:LOGS,community:community,stats:stats});
}

export type Issue={k:string;sel:string;txt:string;extra:string};

/** Detecta texto cortado, caixa estourando o pai e elementos fora da viewport. */
export function auditPage():Issue[] {
 const out:Issue[]=[];
 const path=(el:Element)=>{const p:string[]=[];let n:Element|null=el;for(let i=0;n&&i<5;i++,n=n.parentElement){p.unshift(n.tagName.toLowerCase()+(n.className&&typeof n.className==='string'&&n.className.trim()?'.'+n.className.trim().split(/\s+/).slice(0,3).join('.'):''))}return p.join(' > ')};
 const TEXT='p,span,small,strong,h1,h2,h3,h4,h5,label,a,li,td,th,button,option,summary,code,figcaption,legend';
 const seen=new Set<string>();
 const leaves:{el:Element;r:DOMRect;txt:string;path:string}[]=[];
 const all=Array.from(document.querySelectorAll(TEXT));
 /** Elemento escondido pelo recorte de um ancestral (details fechado, lista rolada,
  *  corpo colapsado): o retângulo existe no layout mas ninguém o enxerga. */
 const clipped=(el:Element,r:DOMRect):boolean=>{
  const back=document.querySelector('.modal-backdrop');
  if(back&&!back.contains(el))return true; // fica atrás do véu do modal: fora de vista
  if(el.closest('details')&&!el.closest('details')?.hasAttribute('open'))return true;
  let d=el.parentElement?el.parentElement.closest('details'):null;
  while(d){if(!d.hasAttribute('open'))return true;d=d.parentElement?d.parentElement.closest('details'):null}
  let n=el.parentElement;
  while(n&&n!==document.body){
   const cs=getComputedStyle(n);
   if(cs.display==='none'||cs.visibility==='hidden')return true;
   if(cs.overflowX!=='visible'||cs.overflowY!=='visible'){
    const pr=n.getBoundingClientRect();
    const w=Math.min(r.right,pr.right)-Math.max(r.left,pr.left);
    const h=Math.min(r.bottom,pr.bottom)-Math.max(r.top,pr.top);
    if(w<=1||h<=1)return true;
    if(w<r.width*0.5||h<r.height*0.5)return true;
   }
   n=n.parentElement;
  }
  return false;
 };
 for(const el of all){
  const r=el.getBoundingClientRect();
  if(r.width<2||r.height<2)continue;
  const cs=getComputedStyle(el);
  if(cs.visibility==='hidden'||cs.display==='none'||cs.opacity==='0')continue;
  const own=Array.from(el.childNodes).filter(n=>n.nodeType===3).map(n=>n.textContent||'').join('').trim();
  if(!own)continue;
  const key=path(el)+'|'+own.slice(0,40);
  if(seen.has(key))continue;
  if(clipped(el,r))continue;
  if(el.scrollWidth>el.clientWidth+1&&cs.overflowX==='hidden'){
   seen.add(key);out.push({k:'texto-cortado-h',sel:path(el),txt:own.slice(0,70),extra:`scrollW=${el.scrollWidth} clientW=${el.clientWidth}`});
  }
  if(el.scrollHeight>el.clientHeight+2&&cs.overflowY==='hidden'){
   seen.add(key);out.push({k:'texto-cortado-v',sel:path(el),txt:own.slice(0,70),extra:`scrollH=${el.scrollHeight} clientH=${el.clientHeight}`});
  }
  const par=el.parentElement;
  if(par&&el.tagName!=='DIV'){
   const pr=par.getBoundingClientRect();
   const pcs=getComputedStyle(par);
   if(pcs.position==='static'||pcs.position==='relative'){
    if(r.right>pr.right+1.5||r.left<pr.left-1.5){
     seen.add(key);out.push({k:'estoura-pai',sel:path(el),txt:own.slice(0,70),extra:`el[${Math.round(r.left)},${Math.round(r.right)}] pai[${Math.round(pr.left)},${Math.round(pr.right)}]`});
    }
   }
  }
  if(r.right>window.innerWidth+2){
   seen.add(key);out.push({k:'fora-da-tela',sel:path(el),txt:own.slice(0,70),extra:`right=${Math.round(r.right)} vw=${window.innerWidth}`});
  }
  leaves.push({el,r,txt:own,path:path(el)});
 }

 // 5. textos sobrepostos (descartando camadas posicionadas de propósito)
 const frags=(el:Element)=>Array.from(el.getClientRects());
 for(let i=0;i<leaves.length;i++)for(let j=i+1;j<leaves.length;j++){
  const a=leaves[i],b=leaves[j];
  if(a.el.contains(b.el)||b.el.contains(a.el))continue;
  const pa=getComputedStyle(a.el).position,pb=getComputedStyle(b.el).position;
  if(pa!=='static'||pb!=='static')continue;
  let bw=0,bh=0;
  for(const x of frags(a.el))for(const y of frags(b.el)){
   const w=Math.min(x.right,y.right)-Math.max(x.left,y.left);
   const h=Math.min(x.bottom,y.bottom)-Math.max(x.top,y.top);
   if(w>1&&h>1&&w*h>bw*bh){bw=w;bh=h}
  }
  if(bw>1&&bh>1){
   const key='overlap|'+a.path+a.txt.slice(0,20)+'|'+b.path+b.txt.slice(0,20);
   if(seen.has(key))continue;
   seen.add(key);out.push({k:'textos-sobrepostos',sel:a.path,txt:a.txt.slice(0,50)+'  ×  '+b.txt.slice(0,50),extra:`sobreposição ${Math.round(bw)}×${Math.round(bh)}px`});
  }
 }

 // 6. caixas irmãs do mesmo grid com alturas diferentes (visualmente torto)
 const boxes=Array.from(document.querySelectorAll('.card,.metric,.module,.preset-card,.profile-card'))
  .filter(el=>{const r=el.getBoundingClientRect();return r.width>10&&r.height>10});
 const groups=new Map<string,Element[]>();
 for(const el of boxes){
  const pr=el.parentElement;if(!pr)continue;
  if(getComputedStyle(pr).display!=='grid')continue;
  const key=String(Math.round(el.getBoundingClientRect().top))+'|'+String(pr.className);
  const g=groups.get(key)||[];g.push(el);groups.set(key,g);
 }
 for(const [,g] of groups){
  if(g.length<2)continue;
  const hs=g.map(el=>el.getBoundingClientRect().bottom);
  const min=Math.min(...hs),max=Math.max(...hs);
  if(max-min>1.5){
   const sel=g.map(el=>path(el)).join(' | ');
   const key='grid|'+sel;
   if(seen.has(key))continue;
   seen.add(key);out.push({k:'caixas-desalinhadas',sel:sel.slice(0,150),txt:'',extra:`bases variam ${Math.round(max-min)}px`});
  }
 }
 return out;
}

export function fmt(issues:Issue[],limit=20):string[] {
 const lines:string[]=[];
 for(const i of issues.slice(0,limit))lines.push(`  [${i.k}] ${i.sel}\n      txt="${i.txt}"  ${i.extra}`);
 if(issues.length>limit)lines.push(`  … +${issues.length-limit} demais`);
 return lines;
}
