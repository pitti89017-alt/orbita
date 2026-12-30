import type { NextConfig } from 'next';
import { TITOLARE } from './src/dati';

if (process.env.VERCEL_ENV === 'production' && !TITOLARE)
  throw new Error('Manca chi risponde del sito: servono ORBITA_NOME e ORBITA_CONTATTO prima di pubblicare.');

const sviluppo = process.env.NODE_ENV === 'development';
// Tutto quello che la pagina usa sta sul sito. Next scrive piccoli script nella pagina: per questo 'unsafe-inline'.
const csp = [
  "default-src 'none'",
  `script-src 'self' 'unsafe-inline'${sviluppo ? " 'unsafe-eval'" : ''}`,
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data: blob:",
  "font-src 'self'",
  `connect-src 'self'${sviluppo ? ' ws:' : ''}`,
  "manifest-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
  "frame-ancestors 'none'",
].join('; ');

export default {
  poweredByHeader: false,
  headers: async () => [{
    source: '/(.*)',
    headers: [
      { key: 'Content-Security-Policy', value: csp },
      { key: 'X-Content-Type-Options', value: 'nosniff' },
      { key: 'X-Frame-Options', value: 'DENY' },
      { key: 'Referrer-Policy', value: 'strict-origin-when-cross-origin' },
      { key: 'Permissions-Policy', value: 'camera=(), microphone=(), geolocation=(), payment=(), usb=()' },
      { key: 'Cross-Origin-Opener-Policy', value: 'same-origin' },
    ],
  }],
} satisfies NextConfig;
