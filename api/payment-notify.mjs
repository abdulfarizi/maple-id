// POST /api/payment-notify
// Called by a seller's phone app when a bank/e-wallet payment notification arrives.
// Header:  x-webhook-secret: <that seller's webhook secret>
// Body:    { "text": "<full notification text>" }
// The secret identifies the seller (only its sha256 is stored). A payment is matched only when the amount
// equals exactly one pending order for that seller AND the buyer's name appears in the text.
// On a match the buyer gets a receipt with a download link (7 days) and the seller gets a paid notice.
import { sb, send, readBody, expireOldOrders, sha256Hex, signFileUrl, ringgitText } from './_shop-core.mjs';
import { sendMail, esc } from './_mail.mjs';

// Pulls the first "RM 12.34" / "RM12.34" / "RM 1,234.56" style amount out of the notification text.
function parseAmountCents(text) {
  const m = text.match(/RM\s?([0-9]{1,3}(?:,[0-9]{3})*|[0-9]+)\.([0-9]{2})/i);
  if (!m) return null;
  return parseInt(m[1].replace(/,/g, ''), 10) * 100 + parseInt(m[2], 10);
}

function normalise(s) {
  return s.toLowerCase().replace(/[^a-z0-9 ]/g, ' ').replace(/\s+/g, ' ').trim();
}

// Receipt to the buyer, and a paid notice to the seller. Errors here never change the payment result.
async function notifyPaid(orderId) {
  const r = await sb(`/rest/v1/orders?id=eq.${orderId}&select=id,buyer_name,buyer_email,amount_cents,products(title,file_path),sellers(display_name,contact_email)`);
  const rows = r.ok ? await r.json() : [];
  const o = rows[0];
  if (!o) return;
  const product = o.products || {};
  const seller = o.sellers || {};
  const amountText = ringgitText(o.amount_cents);
  const link = await signFileUrl(product.file_path, 604800);

  await Promise.all([
    sendMail({
      to: o.buyer_email,
      subject: `Receipt · ${product.title} · ${o.id}`,
      html: `<p>Hi ${esc(o.buyer_name)}, thank you for your payment.</p>
        <p>Order ID: <strong>${esc(o.id)}</strong><br>Item: ${esc(product.title)}<br>Seller: ${esc(seller.display_name)}<br>Amount paid: <strong>${esc(amountText)}</strong></p>
        ${link ? `<p><a href="${esc(link)}">Download your file</a> (link valid for 7 days)</p>` : '<p>Your file will be sent to you shortly.</p>'}`,
    }),
    sendMail({
      to: seller.contact_email,
      subject: `Paid · order ${o.id}`,
      html: `<p>Payment received for order <strong>${esc(o.id)}</strong></p>
        <p>Item: ${esc(product.title)}<br>Amount: <strong>${esc(amountText)}</strong><br>Buyer: ${esc(o.buyer_name)} &lt;${esc(o.buyer_email)}&gt;</p>`,
    }),
  ]);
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
