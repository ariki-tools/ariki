import type { APIRoute } from 'astro';
import { getCollection } from 'astro:content';

const HOST = 'https://ariki.tools';

export const GET: APIRoute = async () => {
  const docs = await getCollection('docs');
  const routes = new Set<string>(['/', '/es/', '/name/', '/es/name/', '/releases/', '/es/releases/', '/history/', '/es/history/']);
  for (const entry of docs) {
    const id = entry.id.replace(/\/index$/, '');
    routes.add(`/${id}/`);
  }
  const urls = [...routes]
    .sort()
    .map((route) => `  <url><loc>${HOST}${route}</loc></url>`)
    .join('\n');
  const xml = `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`;
  return new Response(xml, {
    headers: { 'Content-Type': 'application/xml; charset=utf-8' },
  });
};
