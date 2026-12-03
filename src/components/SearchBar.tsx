import {Search,X} from 'lucide-react';
import type {RefObject} from 'react';
export function SearchBar({value,onChange,inputRef}:{value:string;onChange:(s:string)=>void;inputRef:RefObject<HTMLInputElement|null>}) {
 return <div className="search-bar"><Search size={25} strokeWidth={1.6}/><input ref={inputRef} autoFocus type="search" aria-label="搜索历史" placeholder="搜索内容或 #标签" value={value} onChange={e=>onChange(e.target.value)}/>{value&&<button className="icon-button" aria-label="清除搜索" onClick={()=>onChange('')}><X size={16}/></button>}</div>;
}
