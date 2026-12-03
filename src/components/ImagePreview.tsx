import {useState} from 'react';
import {ZoomIn,ZoomOut,Maximize2} from 'lucide-react';
export function ImagePreview({source,title}:{source:string;title:string}){
 const [zoom,setZoom]=useState(100);
 return <div className="image-viewer"><div className="image-viewer-toolbar"><button className="icon-button" aria-label="缩小图片" disabled={zoom<=100} onClick={()=>setZoom(z=>Math.max(100,z-25))}><ZoomOut size={16}/></button><span>{zoom}%</span><button className="icon-button" aria-label="放大图片" disabled={zoom>=400} onClick={()=>setZoom(z=>Math.min(400,z+25))}><ZoomIn size={16}/></button><button className="icon-button" aria-label="适应窗口" onClick={()=>setZoom(100)}><Maximize2 size={15}/></button></div><div className="image-viewer-scroll"><img className={`preview-image ${zoom>100?'zoomed':''}`} alt={title} src={`data:image/png;base64,${source}`} style={zoom>100?{width:`${zoom}%`,maxWidth:'none',maxHeight:'none'}:undefined}/></div></div>;
}
