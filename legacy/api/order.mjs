// GET /api/order?id=<orderId>
// Returns the order status. Once paid, also returns a download link that expires after 5 minutes.
import { sb, send, SB_URL, SB_SERVICE_KEY } from './_shop-core.mjs';

export default async function handler(req, res) {
  if (req.method !== 'GET') {
    res.setHeader('Allow', 'GET');
    return send(res, 405, { error: 'Method not allowed.' });
  }

  const id = String(req.query?.id || new URL(req.url, 'http://x').searchParams.get('id') || '');
  if (!/^[0-9a-f-]{36}$/i.test(id)) return send(res, 400, { error: 'Unknown order.' });

  const r = await sb(`/rest/v1/orders?id=eq.${id}&select=status,expires_at,product_id,products(file_path,title)`);
  const rows = r.ok ? await r.json() : [];
  const order = rows[0];
  if (!order) return send(res, 404, { error: 'Order not found.' });

  const out = { status: order.status, expiresAt: order.expires_at };
  if (order.status !== 'paid') return send(res, 200, out);

  const filePath = order.products?.file_path;
  const signed = await fetch(`${SB_URL}/storage/v1/object/sign/digital-goods/${filePath.split('/').map(encodeURIComponent).join('/')}`, {
    method: 'POST',
    headers: { apikey: SB_SERVICE_KEY, authorization: `Bearer ${SB_SERVICE_KEY}`, 'content-type': 'application/json' },
    body: JSON.stringify({ expiresIn: 300 }),
  });
  const data = signed.ok ? await signed.json() : null;
  if (!data?.signedURL) return send(res, 500, { error: 'Could not prepare the download. Please contact the seller.' });

  out.downloadUrl = `${SB_URL}/storage/v1${data.signedURL}`;
  out.title = order.products.title;
  return send(res, 200, out);
}
