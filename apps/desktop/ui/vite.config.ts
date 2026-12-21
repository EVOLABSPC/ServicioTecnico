import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';

// Tauri inyecta TAURI_DEV_HOST cuando se desarrolla desde otro dispositivo.
const devHost = process.env['TAURI_DEV_HOST'];

export default defineConfig({
  plugins: [react()],
  // La consola de Vite no debe borrar la salida de Tauri.
  clearScreen: false,
  server: {
    // 0.0.0.0 para que la ventana de vista previa pueda acceder desde fuera del
    // contenedor; allowedHosts abierto porque el host de previsualización es dinámico.
    host: devHost ?? '0.0.0.0',
    port: 1420,
    strictPort: true,
    allowedHosts: true,
    ...(devHost ? { hmr: { protocol: 'ws', host: devHost, port: 1421 } } : {}),
    watch: {
      // El backend Rust se reconstruye con Tauri; no hace falta vigilarlo aquí.
      ignored: ['**/src-tauri/**', '**/../../crates/**'],
    },
  },
  build: {
    // WebView2 en Windows 11 soporta navegadores modernos; se evita transpilar de más.
    target: 'chrome105',
    sourcemap: false,
    outDir: 'dist',
    emptyOutDir: true,
  },
  test: {
    environment: 'jsdom',
    globals: true,
    css: false,
    setupFiles: ['./src/tests/setup.ts'],
    include: ['src/**/*.test.{ts,tsx}'],
    restoreMocks: true,
  },
});
