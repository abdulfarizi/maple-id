// POST /api/payment-notify
// Called by the owner's phone app when a bank/e-wallet payment notification arrives.
// Only shops with a webhook secret (the owner's shop) can call this. Manual shops accept orders by hand.
// Header:  x-webhook-secret: <that seller's webhook secret>
// Body:    { "text": "<full notification text>" }
// The secret identifies the seller (only its sha256 is stored). A payment is matched only when the amount
// equals exactly one pending order for that seller AND the buyer's name appears in the text.
// On a match the buyer gets a receipt with a download link (7 days) and the seller gets a paid notice.
import { sb, send, readBody, expireOldOrders, sha256Hex } from './_shop-core.mjs';
import { notifyPaid } from './_paid.mjs';

// Pulls the first "RM 12.34" / "RM12.34" / "RM 1,234.56" style amount out of the notification text.
function parseAmountCents(text) {
  const m = text.match(/RM\s?([0-9]{1,3}(?:,[0-9]{3})*|[0-9]+)\.([0-9]{2})/i);
  if (!m) return null;
  return parseInt(m[1].replace(/,/g, ''), 10) * 100 + parseInt(m[2], 10);
}

function normalise(s) {
  return s.toLowerCase().replace(/[^a-z0-9 ]/g, ' ').replace(/\s+/g, ' ').trim();
}

export default async function handler(req, res) {
  if (req.method !== 'POST') {
    res.setHeader('Allow', 'POST');
    return send(res, 405, { error: 'Method not allowed.' });
  }

  const secret = String(req.headers['x-webhook-secret'] || '');
  if (!secret) return send(res, 401, { error: 'Unauthorized.' });
  const sr = await sb(`/rest/v1/sellers?webhook_secret_hash=eq.${sha256Hex(secret)}&approved=eq.true&select=id`);
  const sellers = sr.ok ? await sr.json() : [];
  const seller = sellers[0];
  if (!seller) return send(res, 401, { error: 'Unauthorized.' });

  const body = await readBody(req);
  const text = String(body?.text || '').slice(0, 2000);
  if (!text) return send(res, 400, { error: 'Missing text.' });

  const amountCents = parseAmountCents(text);
  let matchedOrderId = null;

  if (amountCents !== null) {
    await expireOldOrders();
    const r = await sb(
      `/rest/v1/orders?status=eq.pending&seller_id=eq.${seller.id}&amount_cents=eq.${amountCents}&expires_at=gt.${encodeURIComponent(new Date().toISOString())}&select=id,buyer_name`
    );
    const candidates = r.ok ? await r.json() : [];

    // The amount is unique among this seller's pending orders, so there is at most one candidate.
    const order = candidates[0];
    if (order) {
      const haystack = ` ${normalise(text)} `;
      const nameParts = normalise(order.buyer_name).split(' ').filter((p) => p.length >= 3);
      const nameFound = nameParts.some((p) => haystack.includes(` ${p} `));

      if (nameFound) {
        const upd = await sb(`/rest/v1/orders?id=eq.${order.id}&status=eq.pending`, {
          method: 'PATCH',
          headers: { Prefer: 'return=representation' },
          body: JSON.stringify({ status: 'paid', paid_at: new Date().toISOString() }),
        });
        const rows = upd.ok ? await upd.json() : [];
        if (rows.length) matchedOrderId = order.id;
      }
    }
  }

  await sb('/rest/v1/payment_events', {
    method: 'POST',
    headers: { Prefer: 'return=minimal' },
    body: JSON.stringify({
      seller_id: seller.id,
      raw_text: text,
      amount_cents: amountCents,
      matched_order_id: matchedOrderId,
    }),
  });

  if (matchedOrderId) {
    try { await notifyPaid(matchedOrderId); } catch { /* the payment is already recorded */ }
  }

  return send(res, 200, { ok: true, matched: Boolean(matchedOrderId) });
}
