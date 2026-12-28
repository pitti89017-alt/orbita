import { createRoot } from 'react-dom/client';
import { App } from './App';
import './stile.css';

performance.mark('Codice letto');
const chiaro = matchMedia('(prefers-color-scheme: light)');
const tema = () => (document.documentElement.dataset.tema = chiaro.matches ? 'chiaro' : 'scuro');
tema();
chiaro.addEventListener('change', tema);

createRoot(document.getElementById('app')!).render(<App />);
