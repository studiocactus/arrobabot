import {test,expect} from '@playwright/test';
import {join} from 'path';
import {OUT,profile,mock} from './ux-helpers';

for(const width of [1100,1680]){
 test(`interpretação por IA é opcional e explica confirmação e custos em ${width}px`,async({page})=>{
  await page.addInitScript(p=>localStorage.setItem('botlive-preview',JSON.stringify({profiles:[p],flows:[],notes:{},presets:[],theme:'dark'})),{...profile,modules:{voice:true}});
  await page.setViewportSize({width,height:1000});await page.goto('/');
  await page.locator('.sidebar').getByRole('button',{name:'Comunidade',exact:true}).click();await page.getByRole('button',{name:'Abrir Controle por voz',exact:true}).click();
  await page.getByRole('button',{name:'Identidade',exact:true}).click();
  await page.getByText('Outros nomes e interpretação',{exact:true}).click();
  const toggle=page.getByRole('switch',{name:'Entender pedidos com IA',exact:true});await expect(toggle).toHaveAttribute('aria-checked','false');
  await toggle.click();await page.getByRole('button',{name:'Salvar identidade e voz',exact:true}).click();
  await expect(toggle).toHaveAttribute('aria-checked','true');
  await expect(page.getByText(/Opcional na Twitch/)).toContainText('pode consumir créditos');
  await expect(page.getByText(/Exemplo:.*agora quero ficar só conversando/)).toBeVisible();
  await toggle.scrollIntoViewIfNeeded();expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.screenshot({path:join(OUT,`botlive-v02036-interpretacao-${width}.png`),fullPage:true,animations:'disabled'});
 });
}
test('dashboard distingue proposta aguardando confirmação de ação executada e proposta expirada',async({page})=>{
 await mock(page);await page.addInitScript(()=>{
  const w=window as any;const original=w.__TAURI_INTERNALS__.invoke;
  w.__TAURI_INTERNALS__.invoke=async(cmd:string,payload:any)=>{
   if(payload?.op==='dashboard.get'){const at=Date.now()/1000;return {platform:{state:'unavailable',data:null},local:{observedAt:at,session:{},request:{at:at-(sessionStorage.getItem('expired')==='yes'?31:0),state:'proposed',text:'Entendi: mudar a categoria para Just Chatting. Confirme em 30 segundos.',delivery:{chat:'sent',voice:'disabled'}}}};}
   return original(cmd,payload);
  };
 });await page.goto('/');await expect(page.getByText('Aguardando sua confirmação',{exact:true})).toBeVisible();
 await page.evaluate(()=>sessionStorage.setItem('expired','yes'));await page.getByRole('button',{name:'Atualizar painel',exact:true}).click();
 await expect(page.getByText('Pedido expirado',{exact:true})).toBeVisible();
});
