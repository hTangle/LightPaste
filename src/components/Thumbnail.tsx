import {useEffect,useRef,useState} from 'react';
import {Image} from 'lucide-react';
let active=0;const queue:Array<()=>void>=[];
function schedule<T>(run:()=>Promise<T>):Promise<T>{return new Promise((resolve,reject)=>{const start=()=>{active++;run().then(resolve,reject).finally(()=>{active--;queue.shift()?.();});};if(active<3)start();else queue.push(start);});}
export function Thumbnail({id,load}:{id:string;load:(id:string)=>Promise<string|null>}){
 const [source,setSource]=useState<string|null>(null);const ref=useRef<HTMLDivElement>(null);
 useEffect(()=>{let canceled=false;setSource(null);let started=false;const start=()=>{if(started)return;started=true;void schedule(()=>canceled?Promise.resolve(null):load(id)).then(value=>{if(!canceled)setSource(value);}).catch(()=>{});};
 const observer=typeof IntersectionObserver==='undefined'?null:new IntersectionObserver(entries=>{if(entries.some(e=>e.isIntersecting)){start();observer?.disconnect();}});
 if(observer&&ref.current)observer.observe(ref.current);else start();return()=>{canceled=true;observer?.disconnect();};},[id,load]);
 return <div ref={ref} className="thumbnail">{source?<img alt="图片缩略图" src={`data:image/png;base64,${source}`}/>:<Image size={21} strokeWidth={1.5}/>}</div>;
}
