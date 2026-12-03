import type {ClipboardApi,ClipItem,Settings,Tag} from '../lib/types';
const image='iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aP9sAAAAASUVORK5CYII=';
export function createTestApi(initial?:ClipItem[]) {
 let items=initial??[
 {id:'1',kind:'text' as const,title:'项目笔记 😀',preview:'项目笔记 😀\n保持专注，把想法留在这里。',copied_at:Date.now(),favorite:false,tag_ids:['work'],width:null,height:null},
 {id:'2',kind:'text' as const,title:'周末清单',preview:'咖啡、散步、一本书',copied_at:Date.now()-10000,favorite:false,tag_ids:[],width:null,height:null},
 {id:'3',kind:'image' as const,title:'设计截图',preview:'PNG 图片',copied_at:Date.now()-20000,favorite:false,tag_ids:[],width:1,height:1}
 ];
 let tags:Tag[]=[{id:'work',name:'工作'}];let settings:Settings={retention_days:30,max_history:5000,shortcut:'Command+Shift+V',auto_paste:false,theme:'system'};
 let paused=false;const deleted:string[]=[],copied:string[]=[];
 const api:ClipboardApi & {deleted:string[];copied:string[]}={deleted,copied,
 thumbnail:async()=>image,setPanelInteracting:async()=>{},
 search:async r=>{const result=items.filter(c=>(!r.kind||c.kind===r.kind)&&(!r.favorite_only||c.favorite)&&(!r.tag_id||c.tag_ids.includes(r.tag_id))&&r.query.split(/\s+/).filter(Boolean).every(q=>q.startsWith('#')?tags.some(t=>t.name===q.slice(1)&&c.tag_ids.includes(t.id)):(c.preview+' '+c.title).toLowerCase().includes(q.toLowerCase())));return {items:result.slice(r.offset,r.offset+r.limit),total:result.length};},
 detail:async id=>{const item=items.find(c=>c.id===id)!;return {item,text:item.kind==='text'?item.preview:null,image_base64:item.kind==='image'?image:null};},
 copy:async id=>{copied.push(id);return '已复制';},activate:async id=>{copied.push(id);return '已复制';},
 favorite:async(id,value)=>{items=items.map(c=>c.id===id?{...c,favorite:value}:c);},setTitle:async(id,title)=>{items=items.map(c=>c.id===id?{...c,title}:c);},
 tags:async()=>[...tags],createTag:async name=>{const tag={id:name,name};tags.push(tag);return tag;},renameTag:async(id,name)=>{tags=tags.map(t=>t.id===id?{...t,name}:t);},deleteTag:async id=>{tags=tags.filter(t=>t.id!==id);items=items.map(c=>({...c,tag_ids:c.tag_ids.filter(t=>t!==id)}));},setTags:async(id,tag_ids)=>{items=items.map(c=>c.id===id?{...c,tag_ids}:c);},
 deleteClip:async id=>{deleted.push(id);items=items.filter(c=>c.id!==id);},clear:async()=>{items=[];},settings:async()=>settings,saveSettings:async s=>{settings=s;},status:async()=>({paused,error:null,bytes_used:4096}),pause:async p=>{paused=p;},hide:async()=>{},startDragging:async()=>{},subscribe:async()=>()=>{}
 };return api;
}
