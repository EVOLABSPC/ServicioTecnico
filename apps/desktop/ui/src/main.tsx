import '@fontsource/inter/400.css';
import '@fontsource/inter/600.css';
import '@fontsource/jetbrains-mono/400.css';

import './design/tokens.css';
import './design/base.css';

import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { App } from './app/App';

const container = document.getElementById('root');

if (!container) {
  throw new Error('No se encontró el elemento #root: revisa index.html');
}

createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
