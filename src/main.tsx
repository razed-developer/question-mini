import React, {useState,useEffect} from 'react';
import {createRoot} from 'react-dom/client';
import {invoke} from '@tauri-apps/api/core';
import './style.css';
const KEY='question-mini:project';
function App(){
 const [url,setUrl]=useState(localStorage.getItem(KEY)||'https://chatgpt.com/');
 const [side,setSide]=useState(localStorage.getItem('qm:side')||'right');
 const [width,setWidth]=useState(Number(localStorage.getItem('qm:width'))||440);
 const [alwaysOnTop,setAlwaysOnTop]=useState(localStorage.getItem('qm:top')==='true');
 const [compact,setCompact]=useState(localStorage.getItem('qm:compact')!=='false');
 const [error,setError]=useState('');
 const [busy,setBusy]=useState(false);
 useEffect(()=>{if(localStorage.getItem(KEY))void open();},[]);
 async function open(){
  setBusy(true);setError('');
  try {
   const parsed=new URL(url);
   if(parsed.origin!=='https://chatgpt.com'||parsed.username||parsed.password)throw new Error('Enter a ChatGPT project URL.');
   await invoke('open_chat',{destination:parsed.href,side,width,alwaysOnTop,compact});
   localStorage.setItem(KEY,parsed.href);
   localStorage.setItem('qm:side',side);localStorage.setItem('qm:width',String(width));localStorage.setItem('qm:top',String(alwaysOnTop));localStorage.setItem('qm:compact',String(compact));
  } catch(e){setError(String(e));}finally{setBusy(false);}
 }
 return <main><h1>Question Mini</h1><p>Choose your ChatGPT project, or open ChatGPT directly.</p><form onSubmit={e=>{e.preventDefault();void open();}}><label htmlFor="project">ChatGPT project URL</label><input id="project" type="url" required value={url} onChange={e=>setUrl(e.target.value)}/><label htmlFor="side">Sidebar edge</label><select id="side" value={side} onChange={e=>setSide(e.target.value)}><option value="left">Left</option><option value="right">Right</option></select><label htmlFor="width">Width: {width}px</label><input id="width" type="range" min="320" max="800" step="20" value={width} onChange={e=>setWidth(Number(e.target.value))}/><label><input type="checkbox" checked={alwaysOnTop} onChange={e=>setAlwaysOnTop(e.target.checked)}/> Always on top</label><label><input type="checkbox" checked={compact} onChange={e=>setCompact(e.target.checked)}/> Compact chat appearance</label><button disabled={busy}>{busy?'Opening…':'Open chat'}</button></form>{error&&<p role="alert">{error}</p>}<small>Your ChatGPT account and conversations stay with ChatGPT.</small></main>;
}
createRoot(document.getElementById('root')!).render(<App/>);