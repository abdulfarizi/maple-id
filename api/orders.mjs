// POST /api/orders  { productId, name, email }
// Creates a pending order for the product's seller. The buyer pays that seller's own QR an exact amount:
// the product price plus a unique sen (01–99), unique per seller, so the seller's phone can match it.
import { sb, send, readBody, expireOldOrders, ringgitText } from './_shop-core.mjs';

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;

export default async function handler(req, res) {
  if (req.method !== 'POST') {
    res.setHeader('Allow', 'POST');
    return send(res, 405, { error: 'Method not allowed.' });
  }

  const body = await readBody(req);
  if (!body) return send(res, 400, { error: 'Bad request body.' });

  const name = String(body.name || '').trim().slice(0, 80);
  const email = String(body.email || '').trim().slice(0, 120);
  const productId = String(body.productId || '');
  if (!name) return send(res, 400, { error: 'Please enter your name.' });
  if (!EMAIL_RE.test(email)) return send(res, 400, { error: 'Please enter a valid email.' });
  if (!/^[0-9a-f-]{36}$/i.test(productId)) return send(res, 400, { error: 'Unknown product.' });

  const pr = await sb(`/rest/v1/products?id=eq.${productId}&active=eq.true&select=id,title,price_ringgit,seller_id,sellers(approved,display_name,qr_url)`);
  const rows = pr.ok ? await pr.json() : [];
  const product = rows[0];
  const seller = product?.sellers;
  if (!product || !seller || !seller.approved) return send(res, 404, { error: 'This product is not available.' });

  await expireOldOrders();
  const base = product.price_ringgit * 100;

  // Try random sen values until one is free for this seller (the unique index enforces it).
  const order = [...Array(99).keys()].map((i) => i + 1).sort(() => Math.random() - 0.5);
  for (const sen of order.slice(0, 20)) {
    const amountCents = base + sen;
    const ins = await sb('/rest/v1/orders?select=id,amount_cents,expires_at', {
      method: 'POST',
      headers: { Prefer: 'return=representation' },
      body: JSON.stringify({
        product_id: product.id,
        seller_id: product.seller_id,
        buyer_name: name,
        buyer_email: email,
        amount_cents: amountCents,
      }),
    });
    if (ins.ok) {
      const [row] = await ins.json();
      return send(res, 201, {
        orderId: row.id,
        amountCents: row.amount_cents,
        amountText: ringgitText(row.amount_cents),
        expiresAt: row.expires_at,
        productTitle: product.title,
        sellerName: seller.display_name,
        qrUrl: seller.qr_url,
      });
    }
    // 409 = that amount is taken by another pending order for this seller; try the next one.
    if (ins.status !== 409) return send(res, 500, { error: 'Could not create the order. Please try again.' });
  }
  return send(res, 503, { error: 'Too many orders right now. Please try again in a minute.' });
}
