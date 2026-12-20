import {test,expect} from '@playwright/test';
import {join} from 'path';
import {OUT,profile} from './ux-helpers';

for(const width of [1100,1680]){
 test(`pedidos direcionados são descobertos no painel e usam a ativação escolhida em ${width}px`,async({page})=>{
  await page.addInitScript(p=>localStorage.setItem('botlive-preview',JSON.stringify({profiles:[p],flows:[],notes:{},presets:[],theme:'dark'})),{...profile,modules:{voice:true}});
  await page.setViewportSize({width,height:1000});await page.goto('/');
  await page.locator('.sidebar').getByRole('button',{name:'Comunidade',exact:true}).click();
  await page.getByRole('button',{name:'Abrir Controle por voz',exact:true}).click();
  const help=page.getByRole('region',{name:'Responder a uma pessoa da Twitch'});
  await expect(help).toBeVisible();
  await expect(help.getByText('arroba, diga para @ana que uso um AT2020',{exact:true})).toBeVisible();
  await page.getByRole('button',{name:'Identidade',exact:true}).click();
  await page.getByLabel('Nome do assistente',{exact:true}).fill('server');
  await page.getByText('Outros nomes e interpretação',{exact:true}).click();
  await page.getByLabel('Outros nomes (opcional)',{exact:true}).fill('arroba');
  await page.getByRole('button',{name:'Salvar identidade e voz',exact:true}).click();
  await page.getByRole('button',{name:'Comandos e microfone',exact:true}).click();
  await expect(help.getByText('server, responda @ana sobre minhas configurações',{exact:true})).toBeVisible();
  await help.scrollIntoViewIfNeeded();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  await page.screenshot({path:join(OUT,`botlive-v02034-assistente-${width}.png`),fullPage:true,animations:'disabled'});
 });
}
