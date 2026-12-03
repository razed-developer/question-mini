import {useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import './notepad.css';

type Note = {id:string; title:string; body:string};
type Notebook = {notes:Note[]; active:string; font:number; dark:boolean};
type Menu = 'File'|'Edit'|'View'|'More';
const key='qm:notebook:v1';
const sizes=[12,14,16,18,20,22,24];
const newNote=():Note=>({id:crypto.randomUUID(),title:'Untitled',body:''});
function initial():Notebook {
 try {
  const data=JSON.parse(localStorage.getItem(key)||'null');
  if(data && Array.isArray(data.notes) && data.notes.length && data.notes.every((n:Note)=>typeof n.id==='string'&&typeof n.title==='string'&&typeof n.body==='string')){
   return {notes:data.notes,active:data.notes.some((n:Note)=>n.id===data.active)?data.active:data.notes[0].id,font:sizes.includes(data.font)?data.font:16,dark:data.dark===true};
  }
 }catch(e){console.error('Unable to read notebook',e);}
 const n=newNote();return {notes:[n],active:n.id,font:16,dark:false};
}
export default function Notepad(){
 const [book,setBook]=useState(initial);
 const [query,setQuery]=useState('');
 const [error,setError]=useState('');
 const [actionError,setActionError]=useState('');
 const [menu,setMenu]=useState<Menu|null>(null);
 const [drawer,setDrawer]=useState(false);
 const [confirmDelete,setConfirmDelete]=useState(false);
 const [wrap,setWrap]=useState(true);
 const editor=useRef<HTMLTextAreaElement>(null);
 const title=useRef<HTMLInputElement>(null);
 const menuBar=useRef<HTMLDivElement>(null);
 const active=book.notes.find(n=>n.id===book.active)||book.notes[0];
 const matches=book.notes.filter(n=>(n.title+' '+n.body).toLowerCase().includes(query.toLowerCase()));
 function update(next:Notebook){
  setBook(next);
  try{localStorage.setItem(key,JSON.stringify(next));setError('');}
  catch(e){setError('Not saved. Copy your text before closing.');console.error(e);}
 }
 function edit(changes:Partial<Note>){update({...book,notes:book.notes.map(n=>n.id===active.id?{...n,...changes}:n)});}
 function focusTitle(){requestAnimationFrame(()=>{title.current?.focus();title.current?.select();});}
 function add(){const n=newNote();setQuery('');update({...book,notes:[...book.notes,n],active:n.id});focusTitle();}
 function remove(){
  const rest=book.notes.filter(n=>n.id!==active.id);if(!rest.length)rest.push(newNote());
  update({...book,notes:rest,active:rest[0].id});setConfirmDelete(false);
 }
 function selectNote(id:string){update({...book,active:id});setDrawer(false);requestAnimationFrame(()=>editor.current?.focus());}
 function changeSize(delta:number){update({...book,font:sizes[Math.max(0,Math.min(sizes.length-1,sizes.indexOf(book.font)+delta))]});}
 function editCommand(command:string){editor.current?.focus();if(command==='selectAll')editor.current?.select();else document.execCommand(command);}
 async function nativeAction(action:'return'|'hide'){setActionError('');try{await invoke('notepad_action',{action});}catch(e){setActionError(String(e));}}
 useEffect(()=>{
  function outside(e:PointerEvent){if(!menuBar.current?.contains(e.target as Node))setMenu(null);}
  function keys(e:KeyboardEvent){if(e.key==='Escape'){setMenu(null);setConfirmDelete(false);setDrawer(false);}if(e.ctrlKey&&e.key.toLowerCase()==='n'){e.preventDefault();add();}}
  document.addEventListener('pointerdown',outside);document.addEventListener('keydown',keys);
  return()=>{document.removeEventListener('pointerdown',outside);document.removeEventListener('keydown',keys);};
 },[book]);
 function item(label:string,action:()=>void,hint?:string){return <button type="button" className="np-menu-item" onClick={()=>{setMenu(null);action();}}><span>{label}</span>{hint&&<span className="np-hint">{hint}</span>}</button>;}
 const words=active.body.trim()?active.body.trim().split(/\s+/).length:0;
 return <section className={'np'+(book.dark?' np-dark':'')} aria-label="Notepad">
  <div className="np-menubar" ref={menuBar}>
   <div className="np-brand" aria-hidden="true"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" strokeWidth="1.5"><rect x="5" y="3" width="14" height="18" rx="2"/><path d="M8 8h8M8 12h8M8 16h5"/></svg></div>
   {(['File','Edit','View','More'] as Menu[]).map(name=><div className="np-menu-anchor" key={name}>
    <button type="button" className="np-menu-trigger" aria-expanded={menu===name} onClick={()=>setMenu(menu===name?null:name)} aria-label={name==='More'?'More options':name}>{name==='More'?'⋯':name}</button>
    {menu===name&&<div className={'np-menu '+(name==='More'?'np-menu-right':'')}>
     {name==='File'&&<>{item('New note',add,'Ctrl+N')}{item('Rename note',focusTitle)}{item('Delete note',()=>setConfirmDelete(true))}<hr/>{item('Close window',()=>void nativeAction('hide'))}</>}
     {name==='Edit'&&<>{item('Undo',()=>editCommand('undo'),'Ctrl+Z')}{item('Redo',()=>editCommand('redo'),'Ctrl+Y')}<hr/>{item('Select all',()=>editCommand('selectAll'),'Ctrl+A')}</>}
     {name==='View'&&<>{item(drawer?'Hide notes':'Show notes',()=>setDrawer(!drawer))}{item(wrap?'Disable word wrap':'Enable word wrap',()=>setWrap(!wrap))}<hr/>{item('Increase text size',()=>changeSize(1))}{item('Decrease text size',()=>changeSize(-1))}{item(book.dark?'Light theme':'Dark theme',()=>update({...book,dark:!book.dark}))}</>}
     {name==='More'&&<>{item('Switch workspace',()=>void nativeAction('return'))}</>}
    </div>}
   </div>)}
   <span className="np-spacer"/>
   <button type="button" className="np-icon" title="Hide window" aria-label="Hide window" onClick={()=>void nativeAction('hide')}><svg viewBox="0 0 20 20" width="16" height="16" stroke="currentColor"><path d="M5 10h10"/></svg></button>
  </div>
  <div className="np-tabs">
   <button type="button" className="np-icon" title="All notes" aria-label="All notes" aria-expanded={drawer} onClick={()=>setDrawer(!drawer)}><svg viewBox="0 0 20 20" width="17" height="17" fill="none" stroke="currentColor" strokeWidth="1.4"><rect x="3" y="4" width="14" height="12" rx="2"/><path d="M7 4v12M10 8h4M10 12h4"/></svg></button>
   <div className="np-tab" title={active.title||'Untitled'}>{active.title||'Untitled'}</div>
   <button type="button" className="np-icon" title="New note" aria-label="New note" onClick={add}>+</button>
  </div>
  {drawer&&<div className="np-drawer">
   <input aria-label="Search notes" placeholder="Find a note…" value={query} onChange={e=>setQuery(e.target.value)}/>
   <div className="np-list">{matches.map(n=><button type="button" key={n.id} aria-pressed={n.id===active.id} onClick={()=>selectNote(n.id)}><strong>{n.title||'Untitled'}</strong><span>{n.body.trim().slice(0,90)||'Empty note'}</span></button>)}{!matches.length&&<p>No matching notes.</p>}</div>
  </div>}
  {confirmDelete&&<div className="np-confirm" role="alert"><span>Delete this note permanently?</span><div><button type="button" onClick={()=>setConfirmDelete(false)}>Cancel</button><button type="button" className="np-danger" onClick={remove}>Delete</button></div></div>}
  <input ref={title} className="np-title" aria-label="Note title" placeholder="Untitled" value={active.title} onChange={e=>edit({title:e.target.value})}/>
  <textarea ref={editor} key={active.id} className="np-editor" aria-label="Note text" placeholder="Start writing…" spellCheck={false} wrap={wrap?'soft':'off'} style={{fontSize:book.font}} defaultValue={active.body} onChange={e=>edit({body:e.target.value})}/>
  {(error||actionError)&&<div className="np-error" role="alert">{error||actionError}</div>}
  <footer className="np-status" role="status"><span>{error?'Not saved':'Saved locally'}</span><span>{words} words · {active.body.length} chars</span><span>{book.font}px</span></footer>
 </section>;
}
