export function applyAccent(color:string){
 const style=document.documentElement.style;
 if(!/^#[0-9a-f]{6}$/i.test(color)){style.removeProperty('--accent');style.removeProperty('--accent-text');style.removeProperty('--accent-ink-dark');style.removeProperty('--accent-ink-light');return}
 const rgb=[1,3,5].map(i=>parseInt(color.slice(i,i+2),16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);
 const l=rgb[0]*.2126+rgb[1]*.7152+rgb[2]*.0722;
 style.setProperty('--accent',color);style.setProperty('--accent-text',l>.179?'#000000':'#ffffff');
 const lum=(channels:number[])=>channels.map(v=>v/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4).reduce((n,v,i)=>n+v*[.2126,.7152,.0722][i],0);
 const dark=lum([29*.75+193*.25,37*.75+198*.25,44*.75+199*.25]),light=lum([193,198,199]);
 const contrast=(a:number,b:number)=>(Math.max(a,b)+.05)/(Math.min(a,b)+.05);
 style.setProperty('--accent-ink-dark',contrast(l,dark)>=4.5?color:'#C1C6C7');style.setProperty('--accent-ink-light',contrast(l,light)>=4.5?color:'#4E4933');
}
/** Preferências de destaque já disponíveis. O primeiro plano calculado por
 * applyAccent adapta texto e ícones ao contraste do tema sem apagar a cor escolhida. */
export const ACCENTS:{name:string;value:string}[]=[
 {name:'Coral',value:'#d9584a'},
 {name:'Âmbar',value:'#b07d1a'},
 {name:'Verde',value:'#28915a'},
 {name:'Azul',value:'#3b82c4'},
 {name:'Violeta',value:'#8f5fd8'},
 {name:'Rosa',value:'#d65597'},
];
