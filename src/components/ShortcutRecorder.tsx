import {useState} from 'react';
export function formatShortcut(value:string):string {
 const mac=/Mac/i.test(navigator.platform);
 return value.split('+').map(key=>({Command:mac?'⌘':'Win',Meta:mac?'⌘':'Win',Control:mac?'⌃':'Ctrl',Alt:mac?'⌥ Option':'Alt',Shift:mac?'⇧':'Shift',Space:'空格',Enter:'Enter',ArrowUp:'↑',ArrowDown:'↓',ArrowLeft:'←',ArrowRight:'→'}[key]??key.replace(/^Key/,'').replace(/^Digit/,''))).join(' + ');
}
export function ShortcutRecorder({value,onChange}:{value:string;onChange:(value:string)=>void}) {
 const [recording,setRecording]=useState(false),[hint,setHint]=useState('');
 return <div className="shortcut-recorder"><input id="shortcut" aria-label="呼出快捷键" readOnly value={recording?'请按组合键…':formatShortcut(value)} onFocus={()=>{setRecording(true);setHint('');}} onBlur={()=>setRecording(false)} onKeyDown={e=>{
  if(e.key==='Tab')return;
  e.preventDefault();e.stopPropagation();
  if(e.key==='Escape'){setRecording(false);e.currentTarget.blur();return;}
  if(e.repeat||e.nativeEvent.isComposing)return;
  if(['Alt','Control','Meta','Shift'].includes(e.key))return;
  const modifiers=[];if(e.ctrlKey)modifiers.push('Control');if(e.altKey)modifiers.push('Alt');if(e.shiftKey)modifiers.push('Shift');if(e.metaKey)modifiers.push('Command');
  if(!modifiers.length){setHint('请同时按 Option / Ctrl / Command 等修饰键');return;}
  const code=e.code;
  if(!/^(Key[A-Z]|Digit[0-9]|F([1-9]|1[0-9]|2[0-4])|Space|Enter|Backspace|Delete|Home|End|PageUp|PageDown|Arrow(Up|Down|Left|Right)|Minus|Equal|BracketLeft|BracketRight|Backslash|Semicolon|Quote|Comma|Period|Slash|Backquote)$/.test(code)){setHint('暂不支持这个按键');return;}
  onChange([...modifiers,code].join('+'));setHint('');setRecording(false);e.currentTarget.blur();
 }}/>{hint&&<small className="shortcut-hint" role="status">{hint}</small>}</div>;
}
