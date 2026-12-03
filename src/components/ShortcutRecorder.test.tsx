import {render,screen,fireEvent} from '@testing-library/react';
import {ShortcutRecorder} from './ShortcutRecorder';
test('records Option Space using physical key without inserting text',()=>{
 let value='Command+Shift+V';render(<ShortcutRecorder value={value} onChange={v=>{value=v;}}/>);
 const recorder=screen.getByRole('textbox',{name:'呼出快捷键'});
 fireEvent.focus(recorder);fireEvent.keyDown(recorder,{key:' ',code:'Space',altKey:true});
 expect(value).toBe('Alt+Space');
});
test('modifier alone and unmodified letter do not replace shortcut',()=>{
 let value='Alt+Space';render(<ShortcutRecorder value={value} onChange={v=>{value=v;}}/>);
 const recorder=screen.getByRole('textbox',{name:'呼出快捷键'});fireEvent.focus(recorder);
 fireEvent.keyDown(recorder,{key:'Alt',code:'AltLeft',altKey:true});expect(value).toBe('Alt+Space');
 fireEvent.keyDown(recorder,{key:'a',code:'KeyA'});expect(value).toBe('Alt+Space');
});
test('recording Enter does not submit settings and physical letters survive Option layout',()=>{
 let value='';let submissions=0;
 render(<form onSubmit={e=>{e.preventDefault();submissions++;}}><ShortcutRecorder value="Alt+Space" onChange={v=>{value=v;}}/></form>);
 const recorder=screen.getByRole('textbox',{name:'呼出快捷键'});fireEvent.focus(recorder);
 fireEvent.keyDown(recorder,{key:'å',code:'KeyA',altKey:true});expect(value).toBe('Alt+KeyA');
 fireEvent.keyDown(recorder,{key:'Enter',code:'Enter',ctrlKey:true});expect(value).toBe('Control+Enter');expect(submissions).toBe(0);
});
