import { daScaricare, SISTEMI, type Sistema, VALE } from '@/versione';

export async function GET(_: Request, { params }: { params: Promise<{ sistema: string }> }) {
  const { sistema } = await params;
  if (!SISTEMI.includes(sistema as Sistema)) return new Response('Questa pagina non esiste.', { status: 404 });
  return new Response(null, {
    status: 302,
    headers: { Location: await daScaricare(sistema as Sistema), 'Cache-Control': `public, max-age=0, s-maxage=${VALE}`, 'X-Robots-Tag': 'noindex' },
  });
}
