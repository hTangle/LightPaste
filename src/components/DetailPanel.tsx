import {Copy,Star,Trash2,Hash,Image,Type} from 'lucide-react';
import type {ClipDetail,Tag} from '../lib/types';
export function DetailPanel({detail,tags,onCopy,onFavorite,onTags,onDelete}:{detail:ClipDetail|null;tags:Tag[];onCopy:()=>void;onFavorite:()=>void;onTags:()=>void;onDelete:()=>void}) {
 if(!detail)return <aside className="detail-panel detail-empty"><span>选择一条历史，查看详情</span></aside>;
 const {item}=detail;
 return <aside className="detail-panel"><div className="detail-heading"><span>内容预览</span><span className="detail-type">{item.kind==='image'?<Image size={14}/>:<Type size={14}/>} {item.kind==='image'?'图片':'文本'}</span></div>
 <div className="detail-content">{detail.image_base64?<div className="image-preview"><img alt={item.title} src={`data:image/png;base64,${detail.image_base64}`}/></div>:<pre>{detail.text}</pre>}</div>
 <div className="detail-info"><div><span>复制时间</span><time>{new Date(item.copied_at).toLocaleString('zh-CN',{month:'2-digit',day:'2-digit',hour:'2-digit',minute:'2-digit'})}</time></div><div><span>{item.kind==='text'?'字符数':'图片尺寸'}</span><span>{item.kind==='text'?Array.from(detail.text??'').length:`${item.width} × ${item.height}`}</span></div></div>
 <div className="detail-tags"><div className="section-label"><span>标签</span><button className="icon-button" aria-label="管理条目标签" onClick={onTags}><Hash size={16}/></button></div><div className="tag-wrap">{item.tag_ids.map(id=>tags.find(t=>t.id===id)).filter(Boolean).map(t=><span className="tag-chip" key={t!.id}>#{t!.name}</span>)}{!item.tag_ids.length&&<button className="text-button" onClick={onTags}>+ 添加标签</button>}</div></div>
 <div className="detail-actions"><button className="primary-button" onClick={onCopy}><Copy size={16}/>复制内容<kbd>↵</kbd></button><div className="secondary-actions"><button onClick={onFavorite}><Star size={16} fill={item.favorite?'currentColor':'none'}/>{item.favorite?'已收藏':'收藏'}</button><button onClick={onDelete}><Trash2 size={16}/>删除</button></div></div></aside>;
}
