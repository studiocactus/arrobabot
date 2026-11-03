import {test,expect} from '@playwright/test';
import {join} from 'path';
import {mock,OUT} from './ux-helpers';

for(const width of [1100,1680]){
 test(`Space Grotesk carrega localmente e mantém legibilidade em ${width}px`,async({page})=>{
  const fontResponses:{url:string;status:number}[]=[];
  page.on('response',r=>{if(r.url().includes('space-grotesk')&&r.url().includes('.woff2'))fontResponses.push({url:r.url(),status:r.status()})});
  await page.route('https://fonts.googleapis.com/**',r=>r.abort());
  await page.route('https://fonts.gstatic.com/**',r=>r.abort());
  await mock(page);await page.setViewportSize({width,height:1000});await page.goto('/');
  await expect(page.getByRole('heading',{name:'Sua live, bem acompanhada.',exact:true})).toBeVisible();
  await page.evaluate(()=>document.fonts.ready);
  expect(await page.evaluate(()=>Array.from(document.fonts).some(f=>f.family.replace(/["']/g,'')==='Space Grotesk'&&f.status==='loaded'))).toBe(true);
  expect(fontResponses.some(r=>new URL(r.url).origin===new URL(page.url()).origin&&r.status===200)).toBe(true);
  const stack=await page.locator('h1').first().evaluate(n=>getComputedStyle(n).fontFamily);
  expect(stack.split(',').map(s=>s.trim().replace(/["']/g,''))).toEqual(['Space Grotesk','Söhne','GT America','Inter','Helvetica Neue','Helvetica','Arial','sans-serif']);
  const cdp=await page.context().newCDPSession(page);
  await cdp.send('DOM.enable');await cdp.send('CSS.enable');
  const doc=await cdp.send('DOM.getDocument');
  const node=await cdp.send('DOM.querySelector',{nodeId:doc.root.nodeId,selector:'h1'});
  const fonts=await cdp.send('CSS.getPlatformFontsForNode',{nodeId:node.nodeId});
  expect(fonts.fonts.some(f=>f.isCustomFont&&f.familyName.includes('Space Grotesk')&&f.glyphCount>0)).toBe(true);
  await cdp.detach();
  for(const screen of ['Visão geral','Voicemod','Inteligência artificial']){
   await page.locator('.sidebar').getByRole('button',{name:screen,exact:true}).click();
   await expect(page.getByRole('heading',{name:screen==='Visão geral'?'Sua live, bem acompanhada.':screen,exact:true})).toBeVisible();
   if(screen==='Voicemod')await page.getByRole('button',{name:/Durante a live/}).click();
   expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),`${screen} sem rolagem horizontal`).toBe(true);
   const name=screen==='Visão geral'?'dashboard':screen==='Voicemod'?'voicemod':'ia';
   await page.screenshot({path:join(OUT,`botlive-v02026-fontes-${name}-${width}.png`),fullPage:true,animations:'disabled'});
  }
 });
}
