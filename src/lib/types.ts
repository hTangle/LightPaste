export interface Tag { id:string; name:string }
export interface ClipItem { id:string; kind:'text'|'image'; title:string; preview:string; copied_at:number; favorite:boolean; tag_ids:string[]; width:number|null; height:number|null }
export interface ClipDetail { item:ClipItem; text:string|null; image_base64:string|null }
export interface SearchRequest { query:string; kind:'text'|'image'|null; favorite_only:boolean; tag_id:string|null; offset:number; limit:number }
export interface SearchPage { items:ClipItem[]; total:number }
export interface Settings { retention_days:number; max_history:number; shortcut:string; auto_paste:boolean; theme:'system'|'light'|'dark' }
export interface Status { paused:boolean; error:string|null; bytes_used:number; auto_paste_available?:boolean;native_material?:boolean }
export interface ClipboardApi {
 openImagePreview?(id:string):Promise<void>;
 thumbnail(id:string):Promise<string|null>; setPanelInteracting(value:boolean):Promise<void>;
 search(request:SearchRequest):Promise<SearchPage>; detail(id:string):Promise<ClipDetail>;
 copy(id:string):Promise<string>; activate(id:string):Promise<string>;
 favorite(id:string,value:boolean):Promise<void>; setTitle(id:string,title:string):Promise<void>;
 tags():Promise<Tag[]>; createTag(name:string):Promise<Tag>; renameTag(id:string,name:string):Promise<void>; deleteTag(id:string):Promise<void>; setTags(id:string,tag_ids:string[]):Promise<void>;
 deleteClip(id:string):Promise<void>; clear():Promise<void>; settings():Promise<Settings>; saveSettings(settings:Settings):Promise<void>;
 status():Promise<Status>; pause(paused:boolean):Promise<void>; hide():Promise<void>; startDragging():Promise<void>; subscribe(callback:()=>void):Promise<()=>void>;
}
