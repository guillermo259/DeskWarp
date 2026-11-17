import '@fontsource-variable/inter';
import React from 'react';
import ReactDOM from 'react-dom/client';
import { App } from './App';
import './styles/globals.css';

const root = document.getElementById('root');

if (!root) {
  throw new Error('No se encontró el contenedor principal.');
}

ReactDOM.createRoot(root).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
