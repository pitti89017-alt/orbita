import { createRoot } from 'react-dom/client';
import { App } from './App';
import './stile.css';

performance.mark('Codice letto');
const chiaro = matchMedia('(prefers-color-scheme: light)');
document.documentElement.dataset.tema = chiaro.matches ? 'chiaro' : 'scuro';

createRoot(document.getElementById('app')!).render(<App />);
