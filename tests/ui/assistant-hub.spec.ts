import {test,expect} from '@playwright/test';
import {join} from 'path';
import {OUT,profile} from './ux-helpers';

test.beforeEach(async({page})=>{
 await page.addInitScript(p=>{if(!localStorage.getItem('botlive-preview'))localStorage.setItem('botlive-preview',JSON.stringify({profiles:[{...p,ai:{personality:'Original',model:'modelo-salvo'},modules:{voice:true,other:true}}],flows:[],notes:{},presets:[],theme:'dark',modules:{'p1:voice':{activation:'server, arroba',micDevice:'physical',silenceMs:800},'p1:tts':{voice:'Voz salva',rate:1.2,limit:420}}}))},profile);
 await page.goto('/');await page.locator('.sidebar').getByRole('button',{name:'Assistente',exact:true}).click();
});

test('identidade e voz compartilham rascunho e preservam provedor, captura e módulos',async({page})=>{
 await page.getByLabel('Nome do assistente',{exact:true}).fill('Cactus');
 await page.getByLabel(/^Como o bot deve conversar\?/).fill('Breve e amigável');
 await page.getByRole('button',{name:'Voz que responde',exact:true}).click();
 await page.getByRole('switch',{name:'Respostas por voz do Arroba',exact:true}).click();
 await page.getByRole('button',{name:'Salvar identidade e voz',exact:true}).click();
 await expect(page.getByRole('button',{name:'Salvar identidade e voz',exact:true})).toBeDisabled();
 const s=await page.evaluate(()=>JSON.parse(localStorage.getItem('botlive-preview')!));
 expect(s.profiles[0].ai).toMatchObject({personality:'Breve e amigável',model:'modelo-salvo'});
 expect(s.profiles[0].modules).toEqual({voice:true,other:true});
 expect(s.modules['p1:voice']).toMatchObject({activation:'Cactus, arroba',spokenReplies:false,micDevice:'physical',silenceMs:800});
 expect(s.modules['p1:tts']).toMatchObject({voice:'Voz salva',rate:1.2,limit:420});
 await page.reload();await page.locator('.sidebar').getByRole('button',{name:'Assistente',exact:true}).click();
 await expect(page.getByLabel('Nome do assistente',{exact:true})).toHaveValue('Cactus');
});

test('texto para voz das automações mantém controle próprio e preserva os outros módulos',async({page})=>{
 await page.getByRole('button',{name:'Voz que responde',exact:true}).click();
 await page.getByRole('switch',{name:'Ativar texto para voz nas automações',exact:true}).click();
 await page.getByRole('button',{name:'Salvar identidade e voz',exact:true}).click();
 await expect(page.getByRole('button',{name:'Salvar identidade e voz',exact:true})).toBeDisabled();
 const s=await page.evaluate(()=>JSON.parse(localStorage.getItem('botlive-preview')!));
 expect(s.profiles[0].modules).toEqual({voice:true,other:true,tts:true});
 expect(s.modules['p1:voice'].spokenReplies).toBe(true);
});

test('troca de seção protege rascunho e conflito mantém os dados digitados',async({page})=>{
 await page.getByLabel('Nome do assistente',{exact:true}).fill('Meu rascunho');
 page.once('dialog',d=>d.dismiss());await page.getByRole('button',{name:'Provedor e conhecimento',exact:true}).click();
 await expect(page.getByLabel('Nome do assistente',{exact:true})).toHaveValue('Meu rascunho');
 await page.evaluate(()=>{const s=JSON.parse(localStorage.getItem('botlive-preview')!);s.modules['p1:voice'].activation='Outra tela';localStorage.setItem('botlive-preview',JSON.stringify(s))});
 await page.getByRole('button',{name:'Salvar identidade e voz',exact:true}).click();
 await expect(page.getByRole('alert')).toContainText('mudou');
 await expect(page.getByLabel('Nome do assistente',{exact:true})).toHaveValue('Meu rascunho');
});

for(const width of [1100,1680])for(const theme of ['dark','light']){
 test(`central legível em ${width}px, tema ${theme}`,async({page})=>{
  await page.setViewportSize({width,height:1000});
  if(theme==='light')await page.getByRole('button',{name:'Alternar tema',exact:true}).click();
  await expect(page.getByLabel('Nome do assistente',{exact:true})).toHaveValue('server');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.screenshot({path:join(OUT,`botlive-v02038-assistente-${theme}-${width}.png`),fullPage:true,animations:'disabled'});
 });
}
