import {render,screen,waitFor,fireEvent} from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import App from './App';
import {createTestApi} from './test/mock-api';
async function menu(){await userEvent.click(screen.getByRole('button',{name:'更多选项'}));}
async function action(name:string){await menu();await userEvent.click(screen.getByRole('menuitem',{name}));}
test('Spotlight default only exposes search and flat results',async()=>{
 render(<App api={createTestApi()}/>);await screen.findByText('项目笔记 😀');
 expect(screen.queryByText('LightPaste')).not.toBeInTheDocument();
 expect(screen.queryByRole('button',{name:'设置'})).not.toBeInTheDocument();
 expect(screen.queryByRole('button',{name:'预览选中内容'})).not.toBeInTheDocument();
 expect(screen.getByRole('searchbox')).toHaveFocus();
});
test('search arrow navigation and Enter activate while IME is protected',async()=>{
 const api=createTestApi();render(<App api={api}/>);await screen.findByText('周末清单');
 const input=screen.getByRole('searchbox');fireEvent.keyDown(input,{key:'ArrowDown'});fireEvent.keyDown(input,{key:'Enter',isComposing:true});expect(api.copied).toEqual([]);
 fireEvent.keyDown(input,{key:'Enter'});expect(api.copied).toEqual(['2']);
 fireEvent.keyDown(input,{key:'Delete'});expect(api.deleted).toEqual([]);
});
test('settings shortcut recording and error keeps dialog',async()=>{
 const api=createTestApi();render(<App api={api}/>);await screen.findByText('项目笔记 😀');await action('设置');
 const recorder=screen.getByRole('textbox',{name:'呼出快捷键'});fireEvent.focus(recorder);fireEvent.keyDown(recorder,{key:' ',code:'Space',altKey:true});
 api.saveSettings=async()=>{throw new Error('快捷键已占用');};await userEvent.click(screen.getByRole('button',{name:'保存设置'}));
 expect(await screen.findByText('快捷键已占用')).toBeInTheDocument();expect(screen.getByRole('dialog',{name:'设置'})).toBeInTheDocument();
});
test('menus expose favorite filter and tag management',async()=>{
 const api=createTestApi();render(<App api={api}/>);await screen.findByText('项目笔记 😀');
 await action('收藏选中内容');await action('只看收藏');
 await waitFor(()=>expect(screen.queryByText('周末清单')).not.toBeInTheDocument());
 expect(screen.getByRole('button',{name:'移除收藏筛选'})).toBeInTheDocument();
 await action('管理条目标签');await userEvent.type(screen.getByPlaceholderText('新标签名称'),'灵感');await userEvent.click(screen.getByRole('button',{name:'创建并添加'}));
 expect(await screen.findByText('灵感')).toBeInTheDocument();
});
test('image filtering and on demand preview',async()=>{
 render(<App api={createTestApi()}/>);await screen.findByText('项目笔记 😀');await action('只看图片');await screen.findByText('设计截图');
 await action('预览选中内容');expect(await screen.findByRole('img',{name:'设计截图'})).toBeInTheDocument();
});
test('search area drags except input and menu control',async()=>{
 const api=createTestApi();let drags=0;api.startDragging=async()=>{drags++;};render(<App api={api}/>);await screen.findByText('项目笔记 😀');
 fireEvent.mouseDown(screen.getByTestId('search-surface'),{button:0});expect(drags).toBe(1);
 fireEvent.mouseDown(screen.getByRole('searchbox'),{button:0});fireEvent.mouseDown(screen.getByRole('button',{name:'更多选项'}),{button:0});expect(drags).toBe(1);
});
test('Esc closes menu before hiding panel',async()=>{
 const api=createTestApi();let hidden=0;api.hide=async()=>{hidden++;};render(<App api={api}/>);await screen.findByText('项目笔记 😀');await menu();
 fireEvent.keyDown(window,{key:'Escape'});expect(screen.queryByRole('menu')).not.toBeInTheDocument();expect(hidden).toBe(0);
 fireEvent.keyDown(window,{key:'Escape'});expect(hidden).toBe(1);
});
test('IME Escape never hides panel and modal focus stays isolated',async()=>{
 const api=createTestApi();let hidden=0;api.hide=async()=>{hidden++;};render(<App api={api}/>);await screen.findByText('项目笔记 😀');
 fireEvent.keyDown(screen.getByRole('searchbox'),{key:'Escape',isComposing:true,keyCode:229});expect(hidden).toBe(0);
 await action('设置');const days=screen.getByLabelText('普通历史保留天数');days.focus();fireEvent.focus(window);expect(days).toHaveFocus();
 const close=screen.getByRole('button',{name:'关闭设置'});close.focus();fireEvent.keyDown(close,{key:'Tab',shiftKey:true});expect(screen.getByRole('button',{name:'保存设置'})).toHaveFocus();
});
test('row tag entry assigns existing tag and visible tag filters history',async()=>{
 render(<App api={createTestApi()}/>);await screen.findByText('周末清单');
 await userEvent.click(screen.getByRole('button',{name:'给周末清单打标签'}));
 await userEvent.click(screen.getByRole('checkbox',{name:'添加标签工作'}));
 await userEvent.click(screen.getByRole('button',{name:'关闭标签'}));
 await waitFor(()=>expect(screen.getAllByRole('button',{name:'按标签工作筛选'})).toHaveLength(2));
 await userEvent.click(screen.getAllByRole('button',{name:'按标签工作筛选'})[0]);
 await waitFor(()=>expect(screen.queryByText('设计截图')).not.toBeInTheDocument());
 expect(screen.getByRole('button',{name:'移除标签筛选'})).toBeInTheDocument();
});
test('image thumbnail and visible preview button open image without copying',async()=>{
 const api=createTestApi();render(<App api={api}/>);await screen.findByText('设计截图');
 await userEvent.click(screen.getByRole('button',{name:'预览图片设计截图'}));
 expect(await screen.findByRole('img',{name:'设计截图'})).toBeInTheDocument();expect(api.copied).toEqual([]);
 await userEvent.click(screen.getByRole('button',{name:'放大图片'}));expect(screen.getByText('125%')).toBeInTheDocument();
 await userEvent.click(screen.getByRole('button',{name:'关闭预览'}));
 await userEvent.click(screen.getByRole('button',{name:'查看设计截图大图'}));
 expect(await screen.findByRole('img',{name:'设计截图'})).toBeInTheDocument();expect(api.copied).toEqual([]);
});
test('desktop image preview uses separate window instead of small panel modal',async()=>{
 const api=createTestApi();const opened:string[]=[];api.openImagePreview=async id=>{opened.push(id);};
 render(<App api={api}/>);await screen.findByText('设计截图');await userEvent.click(screen.getByRole('button',{name:'预览图片设计截图'}));
 expect(opened).toEqual(['3']);expect(screen.queryByRole('dialog',{name:'内容预览'})).not.toBeInTheDocument();expect(api.copied).toEqual([]);
});
test('typing hashtag searches assigned tags',async()=>{
 render(<App api={createTestApi()}/>);await screen.findByText('周末清单');
 await userEvent.type(screen.getByRole('searchbox'),'#工作');
 await waitFor(()=>expect(screen.queryByText('周末清单')).not.toBeInTheDocument());
 expect(screen.getByText('项目笔记 😀')).toBeInTheDocument();
});
test('clear confirmation and storage errors remain explicit',async()=>{
 render(<App api={createTestApi()}/>);await screen.findByText('项目笔记 😀');await action('设置');await userEvent.click(screen.getByRole('button',{name:'清空历史'}));
 expect(screen.getByRole('dialog',{name:'清空全部历史？'})).toBeInTheDocument();await userEvent.click(screen.getByRole('button',{name:'确认清空'}));expect(await screen.findByText('复制一下，留住灵感')).toBeInTheDocument();
});
test('stale search cannot replace new results',async()=>{
 const api=createTestApi();const original=api.search;let resolveOld:((p:{items:[],total:number})=>void)|undefined;api.search=r=>r.query==='old'?new Promise(resolve=>{resolveOld=resolve;}):original(r);
 render(<App api={api}/>);await screen.findByText('项目笔记 😀');fireEvent.change(screen.getByRole('searchbox'),{target:{value:'old'}});await waitFor(()=>expect(resolveOld).toBeDefined());
 fireEvent.change(screen.getByRole('searchbox'),{target:{value:'周末'}});await waitFor(()=>expect(screen.queryByText('项目笔记 😀')).not.toBeInTheDocument());resolveOld!({items:[],total:0});expect(screen.getByText('周末清单')).toBeInTheDocument();
});
