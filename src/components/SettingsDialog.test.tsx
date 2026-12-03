import {render,screen} from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import {SettingsDialog} from './SettingsDialog';
test('shortcut conflict remains visible inside settings',async()=>{
 render(<SettingsDialog settings={{retention_days:30,max_history:5000,shortcut:'Alt+Space',auto_paste:false,theme:'system'}} bytes={0} onSave={async()=>{throw new Error('快捷键已被占用');}} onClear={()=>{}} onClose={()=>{}}/>);
 await userEvent.click(screen.getByRole('button',{name:'保存设置'}));
 expect(await screen.findByRole('alert')).toHaveTextContent('快捷键已被占用');
 expect(screen.getByRole('dialog',{name:'设置'})).toBeInTheDocument();
});
