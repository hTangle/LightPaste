import {render,screen,waitFor} from '@testing-library/react';
import {Thumbnail} from './Thumbnail';
test('old thumbnail response cannot replace new item',async()=>{
 let old:((v:string)=>void)|undefined;const load=(id:string)=>id==='old'?new Promise<string>(resolve=>{old=resolve;}):Promise.resolve('new-image');
 const {rerender}=render(<Thumbnail id="old" load={load}/>);await waitFor(()=>expect(old).toBeDefined());rerender(<Thumbnail id="new" load={load}/>);
 expect(await screen.findByRole('img')).toHaveAttribute('src','data:image/png;base64,new-image');old!('old-image');expect(screen.getByRole('img')).toHaveAttribute('src','data:image/png;base64,new-image');
});
