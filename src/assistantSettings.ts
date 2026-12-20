import type {Profile} from './types';
export type AssistantSettings={name:string;aliases:string;personality:string;spokenReplies:boolean;naturalAi:boolean;voice:string;rate:number;limit:number;microphoneEnabled:boolean;ttsEnabled:boolean};
export type AssistantSnapshot={settings:AssistantSettings;revision:string};
export function assistantSnapshot(profile:Profile,voice:Record<string,unknown>={},tts:Record<string,unknown>={}):AssistantSnapshot{
 const names=String(voice.activation||'').split(',').map(s=>s.trim()).filter(Boolean);
 const settings:AssistantSettings={name:names[0]||'',aliases:names.slice(1).join(', '),personality:profile.ai?.personality||'',spokenReplies:voice.spokenReplies!==false,naturalAi:voice.naturalAi===true,voice:String(tts.voice||''),rate:Number(tts.rate??1),limit:Number(tts.limit??300),microphoneEnabled:profile.modules?.voice===true,ttsEnabled:profile.modules?.tts===true};
 return {settings,revision:JSON.stringify(settings)};
}
