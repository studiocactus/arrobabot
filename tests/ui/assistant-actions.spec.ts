import {test,expect} from '@playwright/test';
import {join} from 'path';
import {mock,OUT,flows} from './ux-helpers';

async function setup(page:any){
 await mock(page);await page.addInitScript((flow:any)=>{
  const w=window as any;const original=w.__TAURI_INTERNALS__.invoke;const callbacks:Record<number,Function>={};let id=100;
  w.__TAURI_INTERNALS__.transformCallback=(fn:Function)=>{callbacks[++id]=fn;return id};
  w.__TAURI_INTERNALS__.invoke=async(cmd:string,payload:any)=>{
   if(cmd==='plugin:event|listen'&&payload.event==='flows-changed'){w.__flowChanged=callbacks[payload.handler];return 100;}
   if(payload?.op==='flows'&&sessionStorage.getItem('draft')==='yes')return [{...flow,id:'draft1',name:'Rascunho · !discord',enabled:false,trigger:{...flow.trigger,pattern:'!discord'},actions:[{...flow.actions[0],text:'Entre no Discord'}]}];
   if(payload?.op==='dashboard.get')return {platform:{state:'unconfigured',data:null},local:{observedAt:Date.now()/1000,session:{},request:sessionStorage.getItem('draft')==='yes'?{at:Date.now()/1000,state:'draft',text:'Rascunho !discord criado desativado.',draftFlowId:'draft1',delivery:{chat:'failed',voice:'disabled'}}:{at:Date.now()/1000,state:'partial',text:'Categoria confirmada. Título sem confirmação.',steps:[{label:'Categoria',value:'Minecraft',state:'completed'},{label:'Título',value:'Título privado de teste '+'X'.repeat(110),state:'unconfirmed'}],delivery:{chat:'sent',voice:'failed'}}}};
   return original(cmd,payload);
  };
 },flows[0]);await page.goto('/');
}

for(const width of [1100,1680])test(`pedido encadeado diferencia etapas, preserva privacidade e abre rascunho no editor atual em ${width}px`,async({page})=>{
 await page.setViewportSize({width,height:1000});await setup(page);
 const request=page.locator('.card').filter({has:page.getByRole('heading',{name:'Último pedido ao Arroba',exact:true})});
 await expect(request.getByText('Concluído parcialmente',{exact:true})).toBeVisible();
 await expect(request.getByText('Concluída',{exact:true})).toBeVisible();await expect(request.getByText('Sem confirmação',{exact:true})).toBeVisible();
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 await page.screenshot({path:join(OUT,`botlive-v02040-pedido-${width}.png`),fullPage:true,animations:'disabled'});
 await page.getByText('Personalizar painel',{exact:true}).click();await page.getByRole('switch',{name:'Modo privacidade',exact:true}).click();
 await expect(request).not.toContainText('Título privado de teste');await expect(request).not.toContainText('Minecraft');
 await page.evaluate(()=>sessionStorage.setItem('draft','yes'));await page.getByRole('button',{name:'Atualizar painel',exact:true}).click();
 await expect(request.getByText('Rascunho criado',{exact:true})).toBeVisible();await request.getByRole('button',{name:'Revisar rascunho em Comandos',exact:true}).click();
 await expect(page.getByRole('switch',{name:'Ativar Rascunho · !discord',exact:true})).toHaveAttribute('aria-checked','false');
 await page.getByRole('button',{name:'Editar Rascunho · !discord',exact:true}).click();
 await expect(page.getByRole('dialog',{name:'Configurar comando',exact:true})).toBeVisible();await expect(page.getByText('Esta automação está desativada',{exact:true})).toBeVisible();
 expect(await page.evaluate(()=>(window as any).__ux.ops.filter((op:string)=>op==='flow.save').length)).toBe(0);
});

test('rascunho criado por voz atualiza a lista aberta sem ativar nem salvar novamente',async({page})=>{
 await setup(page);await page.locator('.sidebar').getByRole('button',{name:'Comandos',exact:true}).click();
 await expect.poll(()=>page.evaluate(()=>typeof (window as any).__flowChanged)).toBe('function');
 await page.evaluate(()=>{sessionStorage.setItem('draft','yes');(window as any).__flowChanged({event:'flows-changed',id:100,payload:{profileId:'p1'}})});
 await expect(page.getByRole('switch',{name:'Ativar Rascunho · !discord',exact:true})).toHaveAttribute('aria-checked','false');
 expect(await page.evaluate(()=>(window as any).__ux.ops.filter((op:string)=>op==='flow.save').length)).toBe(0);
});

for(const width of [1100,1680])test(`novos pedidos são descobertos na central sem exigir IA em ${width}px`,async({page})=>{
 await mock(page);await page.setViewportSize({width,height:1000});await page.goto('/');await page.locator('.sidebar').getByRole('button',{name:'Assistente',exact:true}).click();
 await expect(page.getByText('Peça, confira e confirme',{exact:true})).toBeVisible();await expect(page.getByText(/Sem precisar de IA/)).toBeVisible();
 await expect(page.getByText(/crie o comando !discord:/)).toBeVisible();expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 await page.screenshot({path:join(OUT,`botlive-v02040-assistente-${width}.png`),fullPage:true,animations:'disabled'});
 await page.getByRole('button',{name:'Revisar comandos e rascunhos',exact:true}).click();await expect(page.locator('main h1')).toHaveText('Comandos');
});
