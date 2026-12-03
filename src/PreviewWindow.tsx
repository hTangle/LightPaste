import {useEffect,useState} from 'react';
import {getCurrentWindow} from '@tauri-apps/api/window';
import {Copy} from 'lucide-react';
import {desktopApi} from './lib/api';
import type {ClipDetail} from './lib/types';
import {ImagePreview} from './components/ImagePreview';
export default function PreviewWindow({id}:{id:string}){
 const [detail,setDetail]=useState<ClipDetail|null>(null),[error,setError]=useState(''),[notice,setNotice]=useState('');
 useEffect(()=>{let active=true;void desktopApi.detail(id).then(d=>{if(active)setDetail(d);}).catch(e=>{if(active)setError(String(e));});const close=(e:KeyboardEvent)=>{if(e.key==='Escape'&&!e.isComposing)void getCurrentWindow().close();};window.addEventListener('keydown',close);return()=>{active=false;window.removeEventListener('keydown',close);};},[id]);
 return <main className="large-preview-window"><header><span>{detail?.item.title??'图片预览'}</span><button className="primary-button" disabled={!detail?.image_base64} onClick={()=>void desktopApi.copy(id).then(setNotice).catch(e=>setError(String(e)))}><Copy size={14}/>复制图片</button></header>{error?<p role="alert" className="dialog-error">{error}</p>:detail?.image_base64?<ImagePreview source={detail.image_base64} title={detail.item.title}/>:<p className="loading-state">正在读取图片…</p>}<footer><span>{detail?`${detail.item.width} × ${detail.item.height}`:''}</span><span>{notice||'Esc 关闭 · 支持调整窗口大小'}</span></footer></main>;
}
