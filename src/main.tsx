import React from 'react';
import ReactDOM from 'react-dom/client';
import App from './App';
import './styles.css';
import PreviewWindow from './PreviewWindow';
const previewId=new URLSearchParams(window.location.search).get('preview');
ReactDOM.createRoot(document.getElementById('root')!).render(<React.StrictMode>{previewId?<PreviewWindow id={previewId}/>:<App/>}</React.StrictMode>);
