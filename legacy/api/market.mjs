// GET /api/market            → all active products from approved sellers
// GET /api/market?id=<uuid>  → that one product (used by the item page)
// Never returns webhook secrets or hashes.
import { sb, send } from './_shop-core.mjs';

export default async function handler(req, res) {
  if (req.method !== 'GET') {
    res.setHeader('Allow', 'GET');
    return send(res, 405, { error: 'Method not allowed.' });
  }

  const id = String(new URL(req.url, 'http://x').searchParams.get('id') || '');
  if (id && !/^[0-9a-f-]{36}$/i.test(id)) return send(res, 400, { error: 'Unknown product.' });

  const filter = id ? `&id=eq.${id}` : '';
  const r = await sb(`/rest/v1/products?active=eq.true${filter}&select=id,title,description,price_ringgit,seller_id,sellers(slug,display_name,approved)&order=created_at.desc`);
  if (!r.ok) return send(res, 503, { error: 'Could not load the marketplace.' });
  const rows = await r.json();

  const products = (Array.isArray(rows) ? rows : [])
    .filter((p) => p.sellers && p.sellers.approved)
    .map((p) => ({
      id: p.id,
      title: p.title,
      description: p.description,
      price: p.price_ringgit,
      sellerSlug: p.sellers.slug,
      sellerName: p.sellers.display_name,
    }));

  if (id && !products.length) return send(res, 404, { error: 'This item is not available.' });
  return send(res, 200, { products });
}
