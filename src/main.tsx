import React, {useState,useEffect} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import './style.css';
import Notepad from './Notepad';
const KEY='question-mini:project';
function App({drawer=false,onDone=()=>{}}:{drawer?:boolean,onDone?:()=>void}){
 const [url,setUrl]=useState(localStorage.getItem(KEY)||'https://chatgpt.com/');
 const isWindows=/Windows/i.test(navigator.userAgent);
 const [mode,setMode]=useState(()=>{const saved=localStorage.getItem('qm:mode')||(isWindows?'dock':'snap');return saved==='dock'&&!isWindows?'snap':saved;});
 const [side,setSide]=useState(localStorage.getItem('qm:side')||'right');
 const [width,setWidth]=useState(Number(localStorage.getItem('qm:width'))||440);
 const [hideShortcut,setHideShortcut]=useState(localStorage.getItem('qm:hideShortcut')||'Ctrl+Shift+Space');
 const [noteShortcut,setNoteShortcut]=useState(localStorage.getItem('qm:noteShortcut')||'Ctrl+Shift+B');
 const [alwaysOnTop,setAlwaysOnTop]=useState(localStorage.getItem('qm:top')==='true');
 const [theme,setTheme]=useState(localStorage.getItem('qm:theme')||'#ffffff');
 const [compact,setCompact]=useState(localStorage.getItem('qm:compact')!=='false');
 const [error,setError]=useState('');
 const [busy,setBusy]=useState(false);
 useEffect(()=>{if(!drawer&&localStorage.getItem(KEY))void open();},[]);
 async function open(){
  setBusy(true);setError('');
  try {
   const parsed=new URL(url);
   if(parsed.origin!=='https://chatgpt.com'||parsed.username||parsed.password)throw new Error('Enter a ChatGPT project URL.');
   await invoke('open_chat',{destination:parsed.href,side,width,alwaysOnTop,compact,theme,mode,hideShortcut,noteShortcut});
   localStorage.setItem(KEY,parsed.href);
   localStorage.setItem('qm:hideShortcut',hideShortcut);localStorage.setItem('qm:noteShortcut',noteShortcut);localStorage.setItem('qm:mode',mode);localStorage.setItem('qm:side',side);localStorage.setItem('qm:width',String(width));localStorage.setItem('qm:top',String(alwaysOnTop));localStorage.setItem('qm:compact',String(compact));localStorage.setItem('qm:theme',theme);onDone();
  } catch(e){setError(String(e));}finally{setBusy(false);}
 }
 return <main className={drawer?'qm-settings':''}><h1>{drawer?'Settings':'Question Mini'}</h1>{!drawer&&<p>Choose your ChatGPT project, or open ChatGPT directly.</p>}<form onSubmit={e=>{e.preventDefault();void open();}}><label htmlFor="project">ChatGPT project URL</label><input id="project" type="url" required value={url} onChange={e=>setUrl(e.target.value)}/><label htmlFor="mode">Window mode</label><select id="mode" value={mode} onChange={e=>setMode(e.target.value)}><option value="floating">Floating window</option><option value="snap">Edge placement (no reserved space)</option>{isWindows&&<option value="dock">Reserved desktop sidebar (recommended)</option>}</select><label htmlFor="side">Sidebar edge</label><select id="side" value={side} onChange={e=>setSide(e.target.value)}><option value="left">Left</option><option value="right">Right</option></select><label htmlFor="width">Width: {width}px</label><input id="width" type="range" min="320" max="800" step="20" value={width} onChange={e=>setWidth(Number(e.target.value))}/><label><input type="checkbox" checked={alwaysOnTop} onChange={e=>setAlwaysOnTop(e.target.checked)}/> Always on top</label><label><input type="checkbox" checked={compact} onChange={e=>setCompact(e.target.checked)}/> Compact chat appearance</label><label htmlFor="hideShortcut">Hide / restore shortcut</label><select id="hideShortcut" value={hideShortcut} onChange={e=>setHideShortcut(e.target.value)}>{['Ctrl+Shift+Space','Ctrl+Alt+Space','Ctrl+Shift+F9','Ctrl+Alt+F9'].map(s=><option key={s}>{s}</option>)}</select><label htmlFor="noteShortcut">Notepad shortcut</label><select id="noteShortcut" value={noteShortcut} onChange={e=>setNoteShortcut(e.target.value)}>{['Ctrl+Shift+B','Ctrl+Alt+B','Ctrl+Shift+F10','Ctrl+Alt+F10'].map(s=><option key={s}>{s}</option>)}</select><label htmlFor="theme">Chat background</label><div className="qm-colors">{['#ffffff','#f3f0e8','#e8f1fa','#e8f4eb','#f3eaf7'].map(color=><button key={color} type="button" title={color} aria-label={'Background '+color} aria-pressed={theme===color} style={{background:color}} onClick={()=>setTheme(color)}/>)}<input id="theme" type="color" value={theme} onChange={e=>setTheme(e.target.value)}/></div><button disabled={busy}>{busy?'Applying…':drawer?'Apply settings':'Open chat'}</button></form>{error&&<p role="alert">{error}</p>}<small>Your ChatGPT account and conversations stay with ChatGPT.</small></main>;
}
const paths:Record<string,React.ReactNode>={
 project:<path d="M3 7V5h7l2 3h9v12H3zM3 10h18"/>,
 refresh:<><path d="M20 11a8 8 0 1 0-2.3 6.7M20 4v7h-7"/></>,
 new:<><path d="M12 20H4V4h16v8"/><path d="m13 17 6-6 3 3-6 6-4 1z"/></>,
 window:<><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 8h18M9 14h6m-3-3v6"/></>,
 region:<><path d="M8 3H3v5m13-5h5v5M3 16v5h5m13-5v5h-5"/><rect x="7" y="7" width="10" height="10" strokeDasharray="2 2"/></>,
 help:<><circle cx="12" cy="12" r="9"/><path d="M9 9a3 3 0 0 1 6 0c0 2-3 2-3 4m0 4h.01"/></>,
 settings:<><circle cx="12" cy="12" r="3"/><path d="m10 3-1 3-3 1-3 3 2 2-2 2 3 3 3 1 1 3h4l1-3 3-1 3-3-2-2 2-2-3-3-3-1-1-3z"/></>,
 hide:<><rect x="3" y="4" width="18" height="16" rx="2"/><path d="M15 4v16m-6-12 4 4-4 4"/></>
};
function Toolbar(){
 const [notice,setNotice]=useState('');
 const [failed,setFailed]=useState(false);
 const [capturing,setCapturing]=useState(false);
 useEffect(()=>{if(!notice||failed)return;const timer=setTimeout(()=>setNotice(''),3500);return()=>clearTimeout(timer);},[notice,failed]);
 async function action(name:string){
  if(name==='capture_window'){setCapturing(true);setFailed(false);}
  try{const message=await invoke<string>('toolbar_action',{action:name});if(name==='capture_window'&&message)setNotice(message);}
  catch(e){setFailed(true);setNotice(String(e));}
  finally{if(name==='capture_window')setCapturing(false);}
 }
 function icon(key:string,label:string,click:()=>void,expanded?:boolean){return <button className="qm-icon" title={label} aria-label={label} aria-expanded={expanded} onClick={click}><svg viewBox="0 0 24 24" width="21" height="21" fill="none" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" strokeLinejoin="round">{paths[key]}</svg></button>}
 return <section className="qm-toolbar" aria-label="Question Mini controls">
 {notice?<div className={'qm-capture-status'+(failed?' qm-capture-error':'')}><span role="status" title={notice}>{notice}</span><button className="qm-icon" aria-label="Dismiss message" onClick={()=>setNotice('')}>×</button></div>:<div className="qm-tools">
 {icon('project','Project conversations',()=>void action('project'))}
 {icon('window',capturing?'Capturing window…':(/Windows/i.test(navigator.userAgent)?'Capture last active window (click target first)':'Capture window'),()=>{if(!capturing)void action('capture_window');})}
 {icon('region','Capture area',()=>void action('capture_region'))}
 {icon('refresh','Refresh ChatGPT',()=>void action('refresh'))}
 <span className="qm-spacer"/>
 {icon('new','Notepad',()=>void action('notepad'))}
 {icon('help','Help',()=>void action('help'))}
 {icon('settings','Settings',()=>void action('settings'))}
 {icon('hide','Hide sidebar',()=>void action('hide'))}
 </div>}
 </section>;
}
function Panel({help}:{help:boolean}){
 const [status,setStatus]=useState('');const [busy,setBusy]=useState(false);
 const close=()=>void invoke('toolbar_action',{action:'close_panel'});
 useEffect(()=>{const key=(e:KeyboardEvent)=>{if(e.key==='Escape')close();};window.addEventListener('keydown',key);return()=>window.removeEventListener('keydown',key);},[]);
 async function action(name:string){setBusy(true);try{setStatus(await invoke<string>('toolbar_action',{action:name}));}catch(e){setStatus(String(e));}finally{setBusy(false);}}
 return <div className="qm-panel"><button className="qm-panel-close" aria-label="Close panel" onClick={close}>×</button>{help?<main><h1>Help</h1><div className="qm-dropdown"><button disabled={busy} onClick={()=>void action('update')}>Check for layout update</button><button onClick={()=>void action('restore')}>Restore normal ChatGPT</button>{/Windows/i.test(navigator.userAgent)&&<button onClick={()=>void action('dock_diagnostics')}>Docking diagnostics</button>}<button onClick={()=>void action('inspect_layout')}>Inspect layout (development)</button></div><p><strong>{localStorage.getItem('qm:hideShortcut')||'Ctrl+Shift+Space'}</strong> — hide or restore sidebar<br/><strong>{localStorage.getItem('qm:noteShortcut')||'Ctrl+Shift+B'}</strong> — switch to or from Notepad</p><p role="status" style={{whiteSpace:'pre-wrap',overflowWrap:'anywhere',userSelect:'text'}}>{busy?'Working…':status}</p></main>:<App drawer onDone={close}/>}</div>;
}
createRoot(document.getElementById('root')!).render(location.search.includes('notepad=1')?<Notepad/>:location.search.includes('toolbar=1')?<Toolbar/>:location.search.includes('panel=')?<Panel help={location.search.includes('panel=help')}/>:<App/>);
