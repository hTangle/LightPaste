import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type { ClipboardApi } from './types';
export const desktopApi:ClipboardApi={
 openImagePreview:id=>invoke('open_image_preview',{id}),thumbnail:id=>invoke('get_thumbnail',{id}),setPanelInteracting:interacting=>invoke('set_panel_interacting',{interacting}),
 search:request=>invoke('search_history',{request}),detail:id=>invoke('get_detail',{id}),
 copy:id=>invoke('copy_clip',{id}),activate:id=>invoke('activate_clip',{id}),favorite:(id,value)=>invoke('set_favorite',{id,value}),setTitle:(id,title)=>invoke('set_title',{id,title}),
 tags:()=>invoke('list_tags'),createTag:name=>invoke('create_tag',{name}),renameTag:(id,name)=>invoke('rename_tag',{id,name}),deleteTag:id=>invoke('delete_tag',{id}),setTags:(id,tag_ids)=>invoke('set_tags',{id,tagIds:tag_ids}),
 deleteClip:id=>invoke('delete_clip',{id}),clear:()=>invoke('clear_history'),settings:()=>invoke('get_settings'),saveSettings:settings=>invoke('save_settings',{settings}),
 status:()=>invoke('get_status'),pause:paused=>invoke('set_paused',{paused}),hide:()=>invoke('hide_window'),startDragging:()=>getCurrentWindow().startDragging(),
 subscribe:async callback=>{const off=await listen('history-changed',callback);const status=await listen('capture-status',callback);return()=>{off();status();};}
};
