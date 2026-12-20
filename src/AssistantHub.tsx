import {stopListen} from './listen';
import {useEffect,useState,useCallback} from 'react';
import {Bot,Check,Mic,Volume2,Settings2,Shield,Save,ArrowRight} from 'lucide-react';
import {api,desktop,errorText} from './api';
import type {Profile} from './types';
import {Card,Field,Toggle,MissingOption} from './components';
import {AIScreen} from './AIMemory';
import VoiceCommands from './VoiceCommands';
import useUnsavedChanges from './useUnsavedChanges';
import type {AssistantSettings,AssistantSnapshot} from './assistantSettings';
export type AssistantSection='identity'|'provider'|'voice'|'microphone'|'permissions';
const sections:[AssistantSection,string,typeof Bot][]=[['identity','Identidade',Bot],['provider','Provedor e conhecimento',Settings2],['voice','Voz que responde',Volume2],['microphone','Comandos e microfone',Mic],['permissions','Permissões e testes',Shield]];
export default function AssistantHub({profile,notify,onSaved,onGo,status,initialSection='identity'}:{profile:Profile;notify:(s:string)=>void;onSaved:()=>void;onGo:(page:string)=>void;status:string;initialSection?:AssistantSection}){
 const [section,setSection]=useState<AssistantSection>(initialSection),[base,setBase]=useState<AssistantSnapshot|null>(null),[draft,setDraft]=useState<AssistantSettings|null>(null),[loading,setLoading]=useState(true),[saving,setSaving]=useState(false),[error,setError]=useState(''),[providerDirty,setProviderDirty]=useState(false),[microDirty,setMicroDirty]=useState(false),[voices,setVoices]=useState<{name:string;culture:string}[]>([]),[testing,setTesting]=useState(false);
 const dirty=!!base&&!!draft&&JSON.stringify(base.settings)!==JSON.stringify(draft);
 useUnsavedChanges(dirty||providerDirty||microDirty||saving);
 const load=useCallback(async()=>{setLoading(true);try{const v=await api<AssistantSnapshot>('assistant.settings.get',{profileId:profile.id});if(!v?.settings||typeof v.revision!=='string')throw Error('Configuração do assistente indisponível');setBase(v);setDraft(v.settings);setError('')}catch(e){setError(errorText(e))}finally{setLoading(false)}},[profile.id]);
 useEffect(()=>{void load();if(desktop)void api<{name:string;culture:string}[]>('tts.voices',{profileId:profile.id}).then(v=>setVoices(Array.isArray(v)?v:[])).catch(()=>setVoices([]));},[load,profile.id]);
 function choose(next:AssistantSection){
  if(next===section)return;
  const core=(s:AssistantSection)=>s==='identity'||s==='voice';
  if((providerDirty||microDirty||dirty&&(!core(section)||!core(next)))&&!window.confirm('Há alterações não salvas. Descartar antes de trocar de seção?'))return;
  if(dirty&&(!core(section)||!core(next))&&base)setDraft(base.settings);
  setProviderDirty(false);setMicroDirty(false);setSection(next);if(core(next)&&!core(section))void load();
 }
 async function save(value=draft){if(!value||!base)return;setSaving(true);setError('');try{const v=await api<AssistantSnapshot>('assistant.settings.save',{profileId:profile.id,settings:value,revision:base.revision});if(!v?.settings)throw Error('Não foi possível confirmar o salvamento');setBase(v);setDraft(v.settings);onSaved();notify('Identidade e voz do assistente salvas.')}catch(e){setError(errorText(e));throw e}finally{setSaving(false)}}
 const changed=(patch:Partial<AssistantSettings>)=>setDraft(s=>s?{...s,...patch}:s);
 const activation=base?.settings.name||'seu assistente';
 return <div className="assistant-hub">
  <Card className="assistant-overview"><div><span className="eyebrow">SEU PARCEIRO DE LIVE</span><h2>{base?.settings.name||'Dê uma identidade ao seu assistente'}</h2><p>Configure como ele conversa, ouve e responde. Cada ajuste pertence ao perfil <strong>{profile.name}</strong>.</p></div><span className={'tag '+(status==='online'?'green':'gray')}>{status==='online'?'Chat conectado':'Chat não conectado'}</span>
   <div className="assistant-checklist" aria-label="Checklist de configuração">{[[Boolean(base?.settings.name),'Nome e ativação'],[Boolean(base?.settings.personality),'Personalidade'],[Boolean(profile.ai?.model),'Modelo de IA informado']].map(([ok,label])=><span key={String(label)}>{ok?<Check size={15}/>:<span aria-hidden="true">○</span>}{label}</span>)}</div><small>Este checklist confere a configuração salva. Teste a resposta e o áudio antes da live.</small>
  </Card>
  <nav className="assistant-steps" aria-label="Configuração do assistente">{sections.map(([id,label,Icon])=><button key={id} type="button" aria-current={section===id?'step':undefined} className={section===id?'selected':''} onClick={()=>choose(id)}><Icon size={17}/>{label}</button>)}</nav>
  {error&&<div role="alert" className="notice">{error}<button onClick={()=>{if(!dirty||window.confirm('Descartar o formulário e recarregar a configuração salva?'))void load()}}>Recarregar configuração</button></div>}
  {loading?<p role="status">Carregando configuração…</p>:draft&&base&&<>
   {(section==='identity'||section==='voice')&&<Card title={section==='identity'?'Como sua comunidade conhece o assistente':'A voz que responde aos seus pedidos'}>
    <form onSubmit={e=>{e.preventDefault();void save().catch(()=>{})}}><fieldset disabled={saving} className="assistant-fields">
     {section==='identity'?<>
      <Field label="Nome do assistente" hint="Use um nome para os pedidos por extenso. Deixe vazio para manter comandos que não usam um nome de ativação. O login da conta conectada continua sendo gerenciado em Perfis de bot."><input maxLength={200} value={draft.name} placeholder="Arroba" onChange={e=>changed({name:e.target.value})}/></Field>
      <Field label="Como o bot deve conversar?" hint="Descreva o tom, o humor e as regras de convivência da sua comunidade."><textarea rows={5} value={draft.personality} onChange={e=>changed({personality:e.target.value})}/></Field>
      <div className="tip"><div><strong>Peça, confira e confirme</strong><p className="help">Pelo microfone configurado ou no chat da Twitch. Sem precisar de IA: “{draft.name||'Arroba'}, mude a categoria para Minecraft e coloque o título Construindo com o chat”. A categoria é tratada primeiro; se uma etapa não for confirmada, a seguinte não começa.</p><p className="help">Para criar: “{draft.name||'Arroba'}, crie o comando !discord: Entre no nosso Discord”. Informe o texto e o endereço reais. Só o streamer cria rascunhos por conversa; eles ficam desativados até você revisar e ativar.</p><p className="help">Os dois pedidos mostram um resumo antes de executar. Chame o assistente e diga “confirme” em até 30 segundos ou “cancele”.</p><button type="button" onClick={()=>onGo('commands')}>Revisar comandos e rascunhos</button></div></div>
      <details><summary>Outros nomes e interpretação</summary><Field label="Outros nomes (opcional)" hint="Separe por vírgula. O nome principal e os apelidos usam o mesmo caminho de ativação."><input value={draft.aliases} onChange={e=>changed({aliases:e.target.value})}/></Field>
       <div className="switch-row"><span>Entender pedidos com IA</span><Toggle label="Entender pedidos com IA" checked={draft.naturalAi} onChange={naturalAi=>changed({naturalAi})}/></div><p className="help">Opcional na Twitch. Usa o provedor configurado e pode consumir créditos. A IA propõe título, categoria ou resposta a um @login; você confere e confirma em 30 segundos. Comandos diretos continuam disponíveis.</p><p className="help">Exemplo: “{draft.name||'Arroba'}, agora quero ficar só conversando”. Confira a proposta antes de confirmar.</p>
      </details>
     </>:<>
      <div className="switch-row"><span>Responder por voz aos pedidos</span><Toggle label="Respostas por voz do Arroba" checked={draft.spokenReplies} onChange={spokenReplies=>changed({spokenReplies})}/></div>
      <div className="switch-row"><span>Texto para voz nas automações</span><Toggle label="Ativar texto para voz nas automações" checked={draft.ttsEnabled} onChange={ttsEnabled=>changed({ttsEnabled})}/></div><p className="help">Permite executar etapas Texto para voz de comandos e automações. As confirmações faladas dos pedidos usam o controle acima e funcionam separadamente.</p>
      <Field label="Voz do Windows" hint="A seleção usa as vozes instaladas no computador. A saída é a mesma fonte Áudio do BotLive do OBS."><select value={draft.voice} disabled={!desktop} onChange={e=>changed({voice:e.target.value})}><option value="">Voz padrão em português</option>{draft.voice&&!voices.some(v=>v.name===draft.voice)&&<MissingOption value={draft.voice} label={draft.voice+' · seleção salva'}/>} {voices.map(v=><option key={v.name} value={v.name}>{v.name} · {v.culture}</option>)}</select></Field>
      <Field label={'Velocidade: '+draft.rate}><input type="range" min=".5" max="2" step=".1" value={draft.rate} onChange={e=>changed({rate:+e.target.value})}/></Field>
      <details><summary>Limites de leitura</summary><Field label="Limite de caracteres"><input type="number" min="1" max="500" value={draft.limit} onChange={e=>changed({limit:+e.target.value})}/></Field></details>
      <p className="help">O teste a seguir reproduz áudio real e pode ser ouvido na transmissão se a fonte estiver conectada. Usar fones evita que o microfone capture a voz do próprio bot.</p>
      <div className="row"><button type="button" disabled={!desktop||testing} onClick={async()=>{setTesting(true);try{if(dirty)await save();await api('tts.test',{profileId:profile.id});notify('Voz enviada à saída do BotLive. Confira a audição no OBS.')}catch(e){setError(errorText(e))}finally{setTesting(false)}}}>{testing?'Testando…':dirty?'Salvar e testar voz':'Testar voz'}</button><button type="button" onClick={()=>onGo('audio')}>Conferir saída no OBS<ArrowRight size={15}/></button></div>{!desktop&&<p className="help">Listar e testar vozes exige o aplicativo desktop.</p>}
     </>}
     <footer className="form-footer assistant-save"><span className="help">{dirty?'Alterações não salvas. O salvamento aplica identidade e voz juntas.':'Configuração salva. Os serviços externos são testados separadamente.'}</span><button type="submit" className="primary" disabled={!dirty}><Save size={16}/>{saving?'Salvando…':'Salvar identidade e voz'}</button></footer>
    </fieldset></form>
   </Card>}
   {section==='provider'&&<AIScreen profile={profile} providerOnly onDirtyChange={setProviderDirty} onSaved={()=>{setProviderDirty(false);onSaved()}} notify={notify}/>}
   {section==='microphone'&&<Card title="Comandos e microfone"><p className="help">O nome e a interpretação são ajustados em Identidade; a voz que responde fica em Voz que responde. Aqui você configura a captura e os comandos falados.</p><fieldset disabled={saving} className="assistant-fields"><div className="switch-row"><span>Ativar comandos pelo microfone</span><Toggle label="Ativar comandos pelo microfone" checked={base.settings.microphoneEnabled} onChange={enabled=>void save({...draft,microphoneEnabled:enabled}).then(()=>{if(!enabled)stopListen()}).catch(()=>{})}/></div></fieldset><p className="help">Este controle habilita os comandos de voz. A captura começa quando você liga Escuta contínua abaixo.</p><VoiceCommands profileId={profile.id} notify={notify} centralized enabled={base.settings.microphoneEnabled} onDirtyChange={setMicroDirty}/></Card>}
   {section==='permissions'&&<Card title="Quem pode pedir o quê"><div className="assistant-permissions"><div><h4>Streamer e moderadores</h4><p>Podem pedir alterações de título, categoria e respostas no chat. A fala administrativa vem do microfone local do streamer.</p></div><div><h4>Confirmações protegidas</h4><p>Banimento permanente exige confirmação. Propostas da IA também pedem confirmação e expiram em 30 segundos; espectadores e textos citados não viram ordens.</p></div></div><p className="help">Exemplo: “{activation}, diga para @pessoa que uso um AT2020”. Para a IA interpretar: “{activation}, agora quero ficar só conversando”. Confira o resumo antes de confirmar. Modelos e regras não comprovam entrega real no chat ou áudio ouvido pelo público.</p><div className="row"><button onClick={()=>choose('provider')}>Testar resposta sem publicar</button><button onClick={()=>choose('voice')}>Testar voz no OBS</button><button onClick={()=>onGo('profiles')}>Conferir contas e autorizações</button><button onClick={()=>onGo('settings')}>Acessos locais</button><button onClick={()=>onGo('vozfx')}>Resgates do Voicemod</button></div></Card>}
  </>}
 </div>;
}
