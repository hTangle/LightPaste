import {useEffect,useRef} from 'react';
export interface MenuAction {label:string;action:()=>void;disabled?:boolean;danger?:boolean;group?:string}
export function ActionMenu({actions,onClose}:{actions:MenuAction[];onClose:()=>void}) {
 const ref=useRef<HTMLDivElement>(null);
 useEffect(()=>{ref.current?.querySelector<HTMLButtonElement>('button:not(:disabled)')?.focus();const close=(e:MouseEvent)=>{if(!ref.current?.contains(e.target as Node)&&!(e.target as HTMLElement).closest('[aria-label="更多选项"]'))onClose();};document.addEventListener('mousedown',close);return()=>document.removeEventListener('mousedown',close);},[onClose]);
 return <div className="action-menu" role="menu" aria-label="操作与筛选" ref={ref} onKeyDown={e=>{if(e.key==='ArrowDown'||e.key==='ArrowUp'){e.preventDefault();const buttons=[...ref.current!.querySelectorAll<HTMLButtonElement>('button:not(:disabled)')];const index=buttons.indexOf(document.activeElement as HTMLButtonElement);buttons[(index+(e.key==='ArrowDown'?1:-1)+buttons.length)%buttons.length]?.focus();}if(e.key==='Tab'){onClose();}}}>{actions.map((item,index)=><button role="menuitem" key={item.label} disabled={item.disabled} className={`${item.danger?'danger':''} ${index>0&&actions[index-1].group!==item.group?'menu-divider':''}`} onClick={()=>{onClose();item.action();}}>{item.label}</button>)}</div>;
}
