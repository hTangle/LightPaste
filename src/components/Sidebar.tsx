import {ClipboardList,Star,Type,Image,Hash,Plus,Settings,Pause,Play,Layers} from 'lucide-react';
import type {Tag} from '../lib/types';
export type Filter='all'|'favorite'|'text'|'image';
export function Sidebar({filter,tagId,tags,total,paused,onFilter,onTag,onNewTag,onSettings,onPause}:{filter:Filter;tagId:string|null;tags:Tag[];total:number;paused:boolean;onFilter:(f:Filter)=>void;onTag:(id:string)=>void;onNewTag:()=>void;onSettings:()=>void;onPause:()=>void}) {
 const rows=[['all','全部历史',ClipboardList],['favorite','收藏夹',Star],['text','文本',Type],['image','图片',Image]] as const;
 return <aside className="sidebar"><div className="brand"><span className="brand-mark"><Layers size={20}/></span><span>LightPaste<small>你的灵感，随手可得</small></span></div>
 <nav aria-label="历史分类">{rows.map(([id,name,Icon])=><button key={id} className={`nav-item ${filter===id&&!tagId?'active':''}`} onClick={()=>onFilter(id)}><Icon size={18}/><span>{name}</span>{id==='all'&&<span className="count">{total}</span>}</button>)}</nav>
 <div className="section-label"><span>标签</span><button className="icon-button" aria-label="新建标签" onClick={onNewTag}><Plus size={15}/></button></div>
 <nav aria-label="标签筛选" className="tag-navigation">{tags.map(t=><button key={t.id} className={`nav-item ${tagId===t.id?'active':''}`} onClick={()=>onTag(t.id)}><Hash size={16}/><span>{t.name}</span></button>)}{tags.length===0&&<p className="sidebar-hint">用标签整理常用内容</p>}</nav>
 <div className="sidebar-bottom"><button className="nav-item" onClick={onPause}>{paused?<Play size={17}/>:<Pause size={17}/>}<span>{paused?'恢复记录':'暂停记录'}</span><span className={`status-dot ${paused?'paused':''}`}/></button><button className="nav-item" aria-label="设置" onClick={onSettings}><Settings size={17}/><span>设置</span></button><div className="local-note"><span className="tiny-dot"/>仅存本地 · 加密保存</div></div></aside>;
}
