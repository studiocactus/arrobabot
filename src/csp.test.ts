import {describe,expect,it} from 'vitest';
import conf from '../src-tauri/tauri.conf.json';

type Conf={app:{security:{csp:string}}};
const csp=(conf as Conf).app.security.csp;
const sources=(directive:string)=>csp
 .split(';')
 .map(part=>part.trim())
 .filter(Boolean)
 .find(part=>part.split(/\s+/)[0]===directive)
 ?.split(/\s+/)
 .slice(1)??[];

describe('CSP do aplicativo',()=>{
 it('permite a saída local de sons e o bipe embutido',()=>{
  const media=sources('media-src');
  // Sons importados, alertas e TTS vêm da API local (http://127.0.0.1:porta/asset e /tts).
  expect(media).toContain('http://127.0.0.1:*');
  expect(media).toContain('http://localhost:*');
  // O teste de áudio usa um WAV data URI.
  expect(media).toContain('data:');
 });

 it('permite emotes e capas de música exibidos na prévia do estúdio',()=>{
  const img=sources('img-src');
  expect(img).toContain('https://static-cdn.jtvnw.net');
  expect(img).toContain('https://cdn.betterttv.net');
  expect(img).toContain('https://cdn.7tv.app');
  expect(img).toContain('https://cdn.frankerfacez.com');
  // A capa do Spotify usa i.scdn.co (e variantes em spotifycdn.com).
  expect(img).toContain('https://*.scdn.co');
  expect(img).toContain('https://*.spotifycdn.com');
 });

 it('mantém as proteções básicas do aplicativo',()=>{
  expect(sources('default-src')).toEqual(["'self'"]);
  expect(sources('object-src')).toEqual(["'none'"]);
  expect(sources('base-uri')).toEqual(["'self'"]);
  // Nenhuma diretiva liberou a internet inteira.
  for(const directive of ['default-src','img-src','media-src'])expect(sources(directive)).not.toContain('*');
 });
});
