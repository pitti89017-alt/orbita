import type { MetadataRoute } from 'next';
import { SITO } from '@/dati';

export default (): MetadataRoute.Sitemap => [{ url: SITO }, { url: `${SITO}/privacy` }];
