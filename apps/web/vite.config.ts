import { defineConfig, type ProxyOptions } from 'vite';
import react from '@vitejs/plugin-react';

const apiProxy: ProxyOptions = {
  target: process.env.VITE_API_PROXY_TARGET ?? 'http://127.0.0.1:4000',
  configure(proxy) {
    proxy.on('proxyReq', (proxyRequest, request) => {
      const referer = request.headers.referer;
      let refererOrigin: string | undefined;
      if (typeof referer === 'string') {
        try { refererOrigin = new URL(referer).origin; }
        catch { /* Invalid referers are left for backend origin validation to reject. */ }
      }
      const browserOrigin = typeof request.headers.origin === 'string' ? request.headers.origin : refererOrigin;
      if (browserOrigin) {
        proxyRequest.setHeader('x-taller-proxy-origin', browserOrigin);
        if (!proxyRequest.getHeader('origin')) proxyRequest.setHeader('origin', browserOrigin);
      }
    });
  },
};

export default defineConfig({
  plugins: [react()],
  server: {
    host: '0.0.0.0',
    allowedHosts: true,
    proxy: { '/api': apiProxy, '/health': apiProxy },
  },
});
