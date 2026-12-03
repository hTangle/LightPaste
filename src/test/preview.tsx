// Browser-only test entry. Not imported by production main.tsx or bundled app.
import ReactDOM from 'react-dom/client';
import App from '../App';
import {createTestApi} from './mock-api';
import '../styles.css';
ReactDOM.createRoot(document.getElementById('root')!).render(<App api={createTestApi()}/>);
