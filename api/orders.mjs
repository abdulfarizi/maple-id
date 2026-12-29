// POST /api/orders  { productId, name, email }
// Creates a pending order for the product's seller.
// Two kinds of shop:
//   - The owner's shop (has a webhook secret): shows the seller's DuitNow QR. Payment is matched automatically,
//     and the order expires after 30 minutes if unpaid.
//   - Every other shop (manual): shows the seller's WhatsApp number. The buyer pays by agreement with the seller,
//     and the seller accepts the payment in their shop manager, which completes the order and emails the file.
//     If it is not accepted within 2 days, the order expires and is cancelled.
// Each order gets a unique sen (01–99) per seller so the amount can be told apart from other pending orders.
import { sb, send, readBody, expireOldOrders, ringgitText } from './_shop-core.mjs';
import { sendMail, esc } from './_mail.mjs';

const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const MANUAL_HOURS = 48; // manual orders stay open for 2 days while the buyer arranges payment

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

  const pr = await sb(`/rest/v1/products?id=eq.${productId}&active=eq.true&select=id,title,price_ringgit,seller_id,sellers(approved,display_name,qr_url,contact_email,contact_phone,webhook_secret_hash)`);
  const rows = pr.ok ? await pr.json() : [];
  const product = rows[0];
  const seller = product?.sellers;
  if (!product || !seller || !seller.approved) return send(res, 404, { error: 'This product is not available.' });

  const auto = Boolean(seller.webhook_secret_hash);
  const phoneDigits = String(seller.contact_phone || '').replace(/\D/g, '');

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
        ...(auto ? {} : { expires_at: new Date(Date.now() + MANUAL_HOURS * 3600 * 1000).toISOString() }),
      }),
    });
    if (ins.ok) {
      const [row] = await ins.json();
      const amountText = ringgitText(row.amount_cents);
      const payLine = auto
        ? 'Pay the exact amount using the QR on the M-ID Marketplace. Your file is emailed to you once the payment is confirmed.'
        : `Message ${esc(seller.display_name)} on WhatsApp (+${esc(phoneDigits)}) to arrange payment, quoting the order ID. Your file is emailed to you once the seller accepts the payment. If it is not accepted within 2 days, the order is cancelled.`;

      // Emails never block the order: sendMail returns false if mail isn't set up.
      await Promise.all([
        sendMail({
          to: email,
          subject: `Order ${row.id} · ${product.title}`,
          html: `<p>Hi ${esc(name)},</p>
            <p>Your order for <strong>${esc(product.title)}</strong> from ${esc(seller.display_name)} is placed.</p>
            <p>Order ID: <strong>${esc(row.id)}</strong><br>Amount to pay: <strong>${esc(amountText)}</strong></p>
            <p>${payLine}</p>`,
        }),
        sendMail({
          to: seller.contact_email,
          subject: `New order ${row.id}`,
          html: `<p>New order <strong>${esc(row.id)}</strong></p>
            <p>Item: ${esc(product.title)}<br>Amount: <strong>${esc(amountText)}</strong><br>Buyer: ${esc(name)} &lt;${esc(email)}&gt;</p>
            <p>${auto ? 'Watch for the matching bank notification to confirm payment.' : 'Once the buyer has paid you, accept the order in your shop manager to send the file. Unaccepted orders are cancelled after 2 days.'}</p>`,
        }),
      ]);

      return send(res, 201, {
        orderId: row.id,
        amountCents: row.amount_cents,
        amountText,
        expiresAt: row.expires_at,
        productTitle: product.title,
        sellerName: seller.display_name,
        manual: !auto,
        qrUrl: auto ? seller.qr_url : null,
        contactPhone: auto ? null : phoneDigits,
      });
    }
    // 409 = that amount is taken by another pending order for this seller; try the next one.
    if (ins.status !== 409) return send(res, 500, { error: 'Could not create the order. Please try again.' });
  }
  return send(res, 503, { error: 'Too many orders right now. Please try again in a minute.' });
}
