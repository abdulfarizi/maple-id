// GET /api/market
// Lists active products from approved sellers. Never returns webhook secrets or hashes.
import { sb, send } from './_shop-core.mjs';

export default async function handler(req, res) {
  if (req.method !== 'GET') {
    res.setHeader('Allow', 'GET');
    return send(res, 405, { error: 'Method not allowed.' });
  }

  const r = await sb('/rest/v1/products?active=eq.true&select=id,title,description,price_ringgit,seller_id,sellers(slug,display_name,approved)&order=created_at.desc');
  if (!r.ok) return send(res, 503, { error: 'Could not load the market.' });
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

  return send(res, 200, { products });
}
