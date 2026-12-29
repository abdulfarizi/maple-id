// Receipt to the buyer and a paid notice to the seller, once an order is paid.
// Used by the owner's automatic webhook (payment-notify) and by a seller accepting an order by hand (manage).
// Errors here must never undo a payment, so callers wrap this in try/catch.
import { sb, ringgitText, signFileUrl } from './_shop-core.mjs';
import { sendMail, esc } from './_mail.mjs';

export async function notifyPaid(orderId) {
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
