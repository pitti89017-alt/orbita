import type { MetadataRoute } from 'next';
import { SITO } from '@/dati';

export default (): MetadataRoute.Robots => ({ rules: { userAgent: '*', allow: '/', disallow: '/scarica/' }, sitemap: `${SITO}/sitemap.xml` });
