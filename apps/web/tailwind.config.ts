import type { Config } from 'tailwindcss';
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  theme: {
    extend: {
      colors: { canvas: '#11151c', panel: '#1b222c', line: '#303a47', muted: '#98a5b5', accent: '#43d9bd', warning: '#f3b85b', danger: '#ef7474' },
      fontFamily: { sans: ['Inter', 'ui-sans-serif', 'system-ui'] },
      borderRadius: { card: '14px' },
      boxShadow: { panel: '0 18px 55px rgb(0 0 0 / 22%)' },
    },
  },
  plugins: [],
} satisfies Config;
