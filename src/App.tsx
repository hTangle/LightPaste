import { useState, useEffect, useRef, useCallback } from 'react';
import { Settings as SettingsIcon, Star, Hash, Eye, Copy, Pause, Play, X, Trash2, AlertCircle, Pencil, MoreHorizontal } from 'lucide-react';
import { desktopApi } from './lib/api';
import type { ClipboardApi, ClipItem, ClipDetail, Tag, Settings, Status } from './lib/types';
import { SearchBar } from './components/SearchBar';
import { HistoryList } from './components/HistoryList';
import { TagEditor } from './components/TagEditor';
import { SettingsDialog } from './components/SettingsDialog';
import {ActionMenu,type MenuAction} from './components/ActionMenu';
import {ImagePreview} from './components/ImagePreview';
type Filter = 'all' | 'favorite' | 'text' | 'image';
type Confirmation = { title: string; description: string; action: () => Promise<void> };
export default function App({ api = desktopApi }: { api?: ClipboardApi }) {
  const [menuOpen,setMenuOpen]=useState(false);
  const [filter, setFilter] = useState<Filter>('all');
  const [tagId, setTagId] = useState<string | null>(null);
  const [query, setQuery] = useState('');
  const [debounced, setDebounced] = useState('');
  const [items, setItems] = useState<ClipItem[]>([]);
  const [total, setTotal] = useState(0);
  const [selected, setSelected] = useState<string | null>(null);
  const [detail, setDetail] = useState<ClipDetail | null>(null);
  const [tags, setTags] = useState<Tag[]>([]);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [status, setStatus] = useState<Status>({ paused: false, error: null, bytes_used: 0 });
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [loading, setLoading] = useState(true);
  const [revision, setRevision] = useState(0);
  const [offset, setOffset] = useState(0);
  const [modal, setModal] = useState<'settings' | 'tags' | 'preview' | null>(null);
  const [tagFor, setTagFor] = useState<string | null>(null);
  const [confirmation, setConfirmation] = useState<Confirmation | null>(null);
  const [editingTitle,setEditingTitle]=useState(false);
  const [titleDraft,setTitleDraft]=useState('');
  const inputRef = useRef<HTMLInputElement>(null);
  const searchVersion = useRef(0);
  const detailVersion = useRef(0);
  const refresh = useCallback(() => setRevision(r => r + 1), []);
  const safely = async (action: () => Promise<unknown>): Promise<boolean> => {
    try { await action(); setError(''); refresh(); return true; }
    catch (e) { setError(String(e instanceof Error ? e.message : e)); return false; }
  };
  useEffect(()=>{void api.setPanelInteracting(Boolean(menuOpen||modal||confirmation)).catch(()=>{});return()=>{void api.setPanelInteracting(false).catch(()=>{});};},[api,menuOpen,modal,confirmation]);
  useEffect(()=>{document.documentElement.dataset.material=status.native_material?'native':'opaque';},[status.native_material]);
  useEffect(() => { const timer = setTimeout(() => setDebounced(query), 100); return () => clearTimeout(timer); }, [query]);
  useEffect(() => { setOffset(0); }, [debounced, filter, tagId]);
  useEffect(()=>{const focus=()=>{if(!modal&&!confirmation&&!menuOpen)inputRef.current?.focus();};window.addEventListener('focus',focus);return()=>window.removeEventListener('focus',focus);},[modal,confirmation,menuOpen]);
  useEffect(()=>{if(!modal&&!confirmation)return;const dialog=[...document.querySelectorAll<HTMLElement>('[role="dialog"]')].at(-1);const previous=document.activeElement as HTMLElement;const elements=()=>[...(dialog?.querySelectorAll<HTMLElement>('button:not(:disabled),input:not(:disabled),select:not(:disabled),textarea:not(:disabled)')??[])];elements()[0]?.focus();const trap=(e:KeyboardEvent)=>{if(e.key!=='Tab')return;const items=elements();const first=items[0],last=items.at(-1);if(e.shiftKey&&(document.activeElement===first||!dialog?.contains(document.activeElement))){e.preventDefault();last?.focus();}else if(!e.shiftKey&&(document.activeElement===last||!dialog?.contains(document.activeElement))){e.preventDefault();first?.focus();}};document.addEventListener('keydown',trap);return()=>{document.removeEventListener('keydown',trap);if(previous?.isConnected)previous.focus();else inputRef.current?.focus();};},[modal,confirmation]);
  useEffect(() => {
    let active = true; let unsubscribe: (() => void) | undefined;
    void api.subscribe(refresh).then(off => { if (active) unsubscribe = off; else off(); }).catch(() => {});
    return () => { active = false; unsubscribe?.(); };
  }, [api, refresh]);
  useEffect(() => {
    let active = true;
    void Promise.all([api.tags(), api.settings(), api.status()]).then(([t, s, st]) => {
      if (active) { setTags(t); setSettings(s); setStatus(st); }
    }).catch(e => { if (active) setError(String(e instanceof Error ? e.message : e)); });
    return () => { active = false; };
  }, [api, revision]);
  useEffect(() => {
    const version = ++searchVersion.current; setLoading(true);
    void api.search({ query: debounced, kind: filter === 'text' || filter === 'image' ? filter : null, favorite_only: filter === 'favorite', tag_id: tagId, offset, limit: 50 }).then(page => {
      if (version !== searchVersion.current) return;
      setItems(page.items); setTotal(page.total);
      setSelected(old => page.items.some(i => i.id === old) ? old : page.items[0]?.id ?? null);
    }).catch(e => { if (version === searchVersion.current) setError(String(e instanceof Error ? e.message : e)); })
      .finally(() => { if (version === searchVersion.current) setLoading(false); });
    return () => { searchVersion.current++; };
  }, [api, debounced, filter, tagId, offset, revision]);
  useEffect(() => {
    const version = ++detailVersion.current; setDetail(null);
    if (selected && (modal === 'preview' || modal === 'tags')) void api.detail(selected).then(d => {
      if (version === detailVersion.current) setDetail(d);
    }).catch(e => { if (version === detailVersion.current) setError(String(e)); });
    return () => { detailVersion.current++; };
  }, [api, selected, modal, revision]);
  useEffect(() => {
    const theme = settings?.theme ?? 'system'; const media = window.matchMedia('(prefers-color-scheme: dark)');
    const apply = () => { document.documentElement.dataset.theme = theme === 'system' ? (media.matches ? 'dark' : 'light') : theme; };
    apply(); media.addEventListener('change', apply); return () => media.removeEventListener('change', apply);
  }, [settings?.theme]);
  useEffect(() => { if (!notice) return; const timer = setTimeout(() => setNotice(''), 3000); return () => clearTimeout(timer); }, [notice]);
  const activate = useCallback(async (id: string) => { try { setNotice(await api.activate(id)); } catch (e) { setError(String(e)); } }, [api]);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if(e.isComposing||e.keyCode===229)return;
      if (e.key === 'Escape') { if (confirmation) setConfirmation(null); else if (modal) setModal(null); else if(menuOpen){setMenuOpen(false);inputRef.current?.focus();}else void api.hide(); return; }
      if (modal || confirmation || menuOpen) return;
      if(e.isComposing||e.keyCode===229)return;
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'f') { e.preventDefault(); inputRef.current?.focus(); return; }
      const target = e.target as HTMLElement;
      const searching=target===inputRef.current;
      if (!searching&&target.closest('input,textarea,select,button,[contenteditable="true"]')) return;
      if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
        e.preventDefault(); const at = items.findIndex(i => i.id === selected);
        setSelected(items[Math.max(0, Math.min(items.length - 1, at + (e.key === 'ArrowDown' ? 1 : -1)))]?.id ?? null);
      }
      if (e.key === 'Enter' && selected) { e.preventDefault(); void activate(selected); }
      if (!searching && e.key === ' ' && selected) { e.preventDefault();if(items.find(i=>i.id===selected)?.kind==='image'&&api.openImagePreview)void api.openImagePreview(selected).catch(e=>setError(String(e)));else setModal('preview'); }
    };
    window.addEventListener('keydown', onKey); return () => window.removeEventListener('keydown', onKey);
  }, [api, items, selected, modal, confirmation, menuOpen, activate]);
  useEffect(() => { document.querySelector('.history-item.selected')?.scrollIntoView?.({ block: 'nearest' }); }, [selected]);
  const current = items.find(i => i.id === selected);
  const openTags = (id: string | null) => { setDetail(null);setTagFor(id); setModal('tags'); };
  const editingTagIds=tagFor?(detail?.item.id===tagFor?detail.item.tag_ids:items.find(i=>i.id===tagFor)?.tag_ids??[]):[];
  const remove = () => { if (selected) { const id = selected; setConfirmation({ title: '删除这条历史？', description: '删除后无法撤销。', action: async () => { await api.deleteClip(id); setSelected(null); setDetail(null); setModal(null); } }); } };
  const previewItem=(id:string)=>{setSelected(id);setDetail(null);setEditingTitle(false);if(items.find(i=>i.id===id)?.kind==='image'&&api.openImagePreview){void safely(()=>api.openImagePreview!(id));}else setModal('preview');};
  const closeMenu=useCallback(()=>setMenuOpen(false),[]);
  const actions:MenuAction[]=[
    {label:'预览选中内容',disabled:!selected,action:()=>selected&&previewItem(selected),group:'item'},
    {label:current?.favorite?'取消收藏选中内容':'收藏选中内容',disabled:!current,action:()=>current&&void safely(()=>api.favorite(current.id,!current.favorite)),group:'item'},
    {label:'管理条目标签',disabled:!selected,action:()=>openTags(selected),group:'item'},
    {label:'复制选中内容',disabled:!selected,action:()=>selected&&void safely(async()=>setNotice(await api.copy(selected))),group:'item'},
    {label:'删除选中内容',disabled:!selected,action:remove,danger:true,group:'item'},
    {label:'全部历史',action:()=>{setFilter('all');setTagId(null);},group:'filter'},
    {label:'只看收藏',action:()=>setFilter('favorite'),group:'filter'},
    {label:'只看文本',action:()=>setFilter('text'),group:'filter'},
    {label:'只看图片',action:()=>setFilter('image'),group:'filter'},
    ...tags.map(t=>({label:`筛选 #${t.name}`,action:()=>setTagId(t.id),group:'filter'})),
    {label:'管理标签',action:()=>openTags(null),group:'app'},
    {label:status.paused?'恢复记录':'暂停记录',action:()=>void safely(()=>api.pause(!status.paused)),group:'app'},
    {label:'设置',action:()=>setModal('settings'),group:'app'}
  ];
  return <div className="compact-panel spotlight-panel">
    <header className="search-surface" data-testid="search-surface" onMouseDown={e=>{if(e.button===0&&!(e.target as HTMLElement).closest('button,input,select')){e.preventDefault();void api.startDragging().catch(err=>setError(String(err)));}}}>
      <SearchBar value={query} onChange={value=>{setError('');setQuery(value);}} inputRef={inputRef}/>
      <button className="icon-button more-button" aria-label="更多选项" aria-haspopup="menu" aria-expanded={menuOpen} onClick={()=>setMenuOpen(v=>!v)}><MoreHorizontal size={21}/></button>
    </header>
    {menuOpen&&<ActionMenu actions={actions} onClose={closeMenu}/>}
    {(filter!=='all'||tagId)&&<div className="active-filters">{filter!=='all'&&<button aria-label={`移除${filter==='favorite'?'收藏':filter==='text'?'文本':'图片'}筛选`} onClick={()=>setFilter('all')}>{filter==='favorite'?'收藏':filter==='text'?'文本':'图片'} <X size={11}/></button>}{tagId&&<button aria-label="移除标签筛选" onClick={()=>setTagId(null)}>#{tags.find(t=>t.id===tagId)?.name}<X size={11}/></button>}</div>}
    {(error || status.error) && <div className="error-banner" role="alert"><AlertCircle size={15} /><span>{error || status.error}</span><button className="icon-button" aria-label="重试" onClick={() => { setError(''); refresh(); }}><span>↻</span></button></div>}
    {status.paused && <div className="paused-note">记录已暂停</div>}
    <main className="list-region">{loading && !items.length ? <div className="loading-state">正在读取…</div> : !error && <HistoryList items={items} tags={tags} selected={selected} onSelect={setSelected} onFavorite={clip => void safely(() => api.favorite(clip.id, !clip.favorite))} onActivate={id => void activate(id)} emptySearch={Boolean(debounced || tagId || filter !== 'all')} thumbnail={api.thumbnail} onMenu={id=>{setSelected(id);setMenuOpen(true);}} onTag={id=>{setTagId(id);inputRef.current?.focus();}} onEditTags={id=>{setSelected(id);openTags(id);}} onPreview={previewItem} />}</main>
    {total > 50 && <div className="pagination"><button disabled={!offset} onClick={() => setOffset(Math.max(0, offset - 50))}>上一页</button><span>{offset + 1}–{Math.min(offset + 50, total)} / {total}</span><button disabled={offset + 50 >= total} onClick={() => setOffset(offset + 50)}>下一页</button></div>}

    {notice && <div role="status" className="toast">{notice}</div>}
    {modal === 'preview' && <div className="modal-backdrop"><section className="modal preview-modal" role="dialog" aria-modal="true" aria-label="内容预览"><header>{editingTitle?<form className="title-edit" onSubmit={e=>{e.preventDefault();if(selected)void safely(()=>api.setTitle(selected,titleDraft)).then(ok=>{if(ok)setEditingTitle(false);});}}><input aria-label="内容标题" value={titleDraft} maxLength={120} onChange={e=>setTitleDraft(e.target.value)}/><button className="text-button" aria-label="保存标题">保存</button></form>:<><h2>{current?.title ?? '内容预览'}</h2><button className="icon-button" aria-label="编辑标题" onClick={()=>{setTitleDraft(current?.title??'');setEditingTitle(true);}}><Pencil size={14}/></button></>}<button className="icon-button" aria-label="关闭预览" onClick={() => setModal(null)}><X size={18} /></button></header>{detail ? detail.image_base64 ? <ImagePreview key={detail.item.id} source={detail.image_base64} title={detail.item.title}/> : <pre className="preview-text">{detail.text}</pre> : <p>正在读取…</p>}<div className="preview-footer"><span>{current?.kind === 'image' ? `${current.width} × ${current.height}` : '纯文本'}</span><button className="primary-button" onClick={() => selected && void safely(async () => setNotice(await api.copy(selected)))}><Copy size={14} />复制</button></div></section></div>}
    {modal === 'settings' && settings && <SettingsDialog settings={settings} bytes={status.bytes_used} autoPasteAvailable={status.auto_paste_available} onSave={async s => { await api.saveSettings(s); setSettings(s);refresh(); }} onClose={() => setModal(null)} onClear={() => setConfirmation({ title: '清空全部历史？', description: '包含收藏内容，删除后无法撤销。标签和设置会保留。不保证物理安全擦除。', action: async () => { await api.clear(); setSelected(null); setDetail(null); setModal(null); } })} />}
    {modal === 'tags' && <TagEditor tags={tags} selected={tagFor ? editingTagIds : null} onClose={() => setModal(null)} onToggle={id => { if (tagFor) { const ids = editingTagIds; void safely(() => api.setTags(tagFor, ids.includes(id) ? ids.filter(t => t !== id) : [...ids, id])); } }} onCreate={async name => { const ok = await safely(async () => { const tag = await api.createTag(name); if (tagFor) await api.setTags(tagFor, [...editingTagIds, tag.id]); }); if (!ok) throw new Error('标签创建失败'); }} onRename={async (id, name) => { if (!await safely(() => api.renameTag(id, name))) throw new Error('标签重命名失败'); }} onDelete={id => setConfirmation({ title: '删除这个标签？', description: '从所有历史移除此标签，不删除历史内容。', action: () => api.deleteTag(id) })} />}
    {confirmation && <div className="modal-backdrop confirmation-backdrop"><section className="modal confirmation-modal" role="dialog" aria-modal="true" aria-label={confirmation.title}><header><h2>{confirmation.title}</h2><button className="icon-button" aria-label="取消" onClick={() => setConfirmation(null)}><X size={18} /></button></header><p>{confirmation.description}</p><div className="confirmation-actions"><button className="secondary-button" onClick={() => setConfirmation(null)}>取消</button><button className="danger-button" onClick={() => void safely(async () => { await confirmation.action(); setConfirmation(null); })}>{confirmation.title === '清空全部历史？' ? '确认清空' : '确认删除'}</button></div></section></div>}
  </div>;
}
