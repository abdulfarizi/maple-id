// /api/manage — the signed-in seller runs their own shop. Every call needs: Authorization: Bearer <token>.
// The seller is found from sellers.user_id, so each seller can only change their own shop.
// POST ?action=register   → open a shop   { display_name, contact_email, contact_phone }
// POST ?action=contact    → update contacts { contact_email, contact_phone }
// GET                     → shop info + this seller's items
// GET ?orders=1           → this seller's recent orders
// POST                    → add an item   { title, description, price_ringgit, file_path }
// PATCH ?id=<uuid>        → edit an item  { title, description, price_ringgit, active }
// PATCH ?order=<uuid>     → accept a payment (manual shops only)  { action: 'accept' }
import { sb, send, readBody, expireOldOrders, SB_URL, SB_SERVICE_KEY } from './_shop-core.mjs';
import { notifyPaid } from './_paid.mjs';

const UUID = /^[0-9a-f-]{36}$/i;
const FILE_RE = /^[A-Za-z0-9][A-Za-z0-9._ \-\/]{0,200}$/;
const EMAIL_RE = /^[^\s@]+@[^\s@]+\.[^\s@]+$/;
const PHONE_RE = /^\+?[0-9]{8,15}$/;

async function currentUser(token) {
  const r = await fetch(`${SB_URL}/auth/v1/user`, {
    headers: { apikey: SB_SERVICE_KEY, authorization: `Bearer ${token}` },
  });
  if (!r.ok) return null;
  const u = await r.json().catch(() => null);
  return u && u.id ? u : null;
}

async function fileExists(path) {
  const r = await fetch(`${SB_URL}/storage/v1/object/info/digital-goods/${path.split('/').map(encodeURIComponent).join('/')}`, {
    headers: { apikey: SB_SERVICE_KEY, authorization: `Bearer ${SB_SERVICE_KEY}` },
  });
  return r.ok;
}

async function sellerFor(uid) {
  const r = await sb(`/rest/v1/sellers?user_id=eq.${uid}&select=id,slug,display_name,contact_email,contact_phone,qr_url,approved,webhook_secret_hash`);
  const rows = r.ok ? await r.json() : [];
  return rows[0] || null;
}

// Only what the seller's own page needs. The webhook hash is never sent back.
function shopInfo(s) {
  return {
    id: s.id,
    slug: s.slug,
    display_name: s.display_name,
    contact_email: s.contact_email,
    contact_phone: s.contact_phone,
    auto: Boolean(s.webhook_secret_hash),
  };
}

function contactFields(b) {
  const email = String(b.contact_email || '').trim().slice(0, 120);
  const phone = String(b.contact_phone || '').replace(/[\s-]/g, '');
  if (!EMAIL_RE.test(email)) return { error: 'Enter a valid email.' };
  if (!PHONE_RE.test(phone)) return { error: 'Enter a WhatsApp number with the country code, for example 60123456789.' };
  return { email, phone };
}

function makeSlug(name) {
  const base = String(name).toLowerCase().normalize('NFKD').replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '').slice(0, 24) || 'shop';
  return `${base}-${Math.random().toString(36).slice(2, 6)}`;
}

async function register(user, b) {
  if (await sellerFor(user.id)) return [409, { error: 'You already have a shop.' }];
  const name = String(b.display_name || '').trim().slice(0, 40);
  if (!name) return [400, { error: 'Give your shop a name.' }];
  const c = contactFields(b);
  if (c.error) return [400, { error: c.error }];

  for (let i = 0; i < 3; i++) {
    const ins = await sb('/rest/v1/sellers?select=id,slug,display_name,contact_email,contact_phone,qr_url,approved,webhook_secret_hash', {
      method: 'POST',
      headers: { Prefer: 'return=representation' },
      body: JSON.stringify({
        user_id: user.id,
        slug: makeSlug(name),
        display_name: name,
        contact_email: c.email,
        contact_phone: c.phone,
        approved: true,
      }),
    });
    if (ins.ok) {
      const [row] = await ins.json();
      return [201, { seller: shopInfo(row) }];
    }
  }
  return [503, { error: 'Could not open the shop. Please try again.' }];
}

function cleanFields(b) {
  const out = {};
  if (b.title !== undefined) out.title = String(b.title || '').trim().slice(0, 80);
  if (b.description !== undefined) out.description = String(b.description || '').trim().slice(0, 400);
  if (b.price_ringgit !== undefined) {
    const p = Math.round(Number(b.price_ringgit));
    if (!Number.isFinite(p) || p < 1 || p > 100000) return { error: 'Price must be a whole number of ringgit (1 or more).' };
    out.price_ringgit = p;
  }
  if (b.active !== undefined) out.active = b.active === true || b.active === 'true';
  return { out };
}

export default async function handler(req, res) {
  const token = String(req.headers.authorization || '').replace(/^Bearer\s+/i, '').trim();
  if (!token) return send(res, 401, { error: 'Please log in again.' });
  const user = await currentUser(token);
  if (!user) return send(res, 401, { error: 'Your login has expired. Please log in again.' });

  const url = new URL(req.url, 'http://x');
  const action = url.searchParams.get('action') || '';

  if (req.method === 'POST' && action === 'register') {
    const b = await readBody(req);
    if (!b) return send(res, 400, { error: 'Bad request body.' });
    const [status, body] = await register(user, b);
    return send(res, status, body);
  }

  const seller = await sellerFor(user.id);
  if (!seller) return send(res, 403, { error: 'Open your shop first.', code: 'no_seller' });
  if (!seller.approved) return send(res, 403, { error: 'Your shop is paused. Contact M-ID.' });

  if (req.method === 'POST' && action === 'contact') {
    const b = await readBody(req);
    if (!b) return send(res, 400, { error: 'Bad request body.' });
    const c = contactFields(b);
    if (c.error) return send(res, 400, { error: c.error });
    const up = await sb(`/rest/v1/sellers?id=eq.${seller.id}&select=id,slug,display_name,contact_email,contact_phone,webhook_secret_hash`, {
      method: 'PATCH',
      headers: { Prefer: 'return=representation' },
      body: JSON.stringify({ contact_email: c.email, contact_phone: c.phone }),
    });
    const rows = up.ok ? await up.json() : [];
    if (!rows.length) return send(res, 503, { error: 'Could not save your contacts.' });
    return send(res, 200, { seller: shopInfo(rows[0]) });
  }

  if (req.method === 'GET') {
    if (url.searchParams.get('orders')) {
      await expireOldOrders();
      const r = await sb(`/rest/v1/orders?seller_id=eq.${seller.id}&status=in.(pending,paid)&select=id,buyer_name,buyer_email,amount_cents,status,created_at,paid_at,products(title)&order=created_at.desc&limit=100`);
      if (!r.ok) return send(res, 503, { error: 'Could not load your orders.' });
      return send(res, 200, { orders: await r.json() });
    }
    const r = await sb(`/rest/v1/products?seller_id=eq.${seller.id}&select=id,title,description,price_ringgit,file_path,active,created_at&order=created_at.desc`);
    if (!r.ok) return send(res, 503, { error: 'Could not load your items.' });
    return send(res, 200, { seller: shopInfo(seller), products: await r.json() });
  }

  if (req.method === 'POST') {
    const b = await readBody(req);
    if (!b) return send(res, 400, { error: 'Bad request body.' });
    const f = cleanFields(b);
    if (f.error) return send(res, 400, { error: f.error });
    const title = f.out.title;
    const filePath = String(b.file_path || '').trim();
    if (!title) return send(res, 400, { error: 'Give the item a title.' });
    // Files must sit in this seller's own folder, so nobody can sell someone else's file.
    if (!FILE_RE.test(filePath) || filePath.includes('..') || !filePath.startsWith(`${user.id}/`)) {
      return send(res, 400, { error: 'Upload the file first.' });
    }
    if (!(await fileExists(filePath))) return send(res, 400, { error: 'That file is not in the digital-goods bucket yet.' });

    const ins = await sb('/rest/v1/products?select=id,title,description,price_ringgit,file_path,active', {
      method: 'POST',
      headers: { Prefer: 'return=representation' },
      body: JSON.stringify({
        seller_id: seller.id,
        title,
        description: f.out.description || '',
        price_ringgit: f.out.price_ringgit || 1,
        file_path: filePath,
        active: b.active !== false,
      }),
    });
    if (!ins.ok) return send(res, 400, { error: 'Could not save the item.' });
    const [row] = await ins.json();
    return send(res, 201, { product: row });
  }

  if (req.method === 'PATCH') {
    const orderId = url.searchParams.get('order') || '';
    if (orderId) {
      if (!UUID.test(orderId)) return send(res, 400, { error: 'Unknown order.' });
      if (seller.webhook_secret_hash) return send(res, 403, { error: 'Payments for your shop are confirmed automatically.' });
      await expireOldOrders();
      const up = await sb(`/rest/v1/orders?id=eq.${orderId}&seller_id=eq.${seller.id}&status=eq.pending&select=id`, {
        method: 'PATCH',
        headers: { Prefer: 'return=representation' },
        body: JSON.stringify({ status: 'paid', paid_at: new Date().toISOString() }),
      });
      const rows = up.ok ? await up.json() : [];
      if (!rows.length) return send(res, 404, { error: 'That order is no longer waiting for payment.' });
      await sb('/rest/v1/payment_events', {
        method: 'POST',
        headers: { Prefer: 'return=minimal' },
        body: JSON.stringify({ seller_id: seller.id, raw_text: 'Accepted by the seller by hand', amount_cents: null, matched_order_id: orderId }),
      });
      try { await notifyPaid(orderId); } catch { /* the order is already accepted */ }
      return send(res, 200, { ok: true });
    }

    if (!UUID.test(url.searchParams.get('id') || '')) return send(res, 400, { error: 'Unknown item.' });
    const id = url.searchParams.get('id');
    const b = await readBody(req);
    if (!b) return send(res, 400, { error: 'Bad request body.' });
    const f = cleanFields(b);
    if (f.error) return send(res, 400, { error: f.error });
    if (!Object.keys(f.out).length) return send(res, 400, { error: 'Nothing to save.' });
    const up = await sb(`/rest/v1/products?id=eq.${id}&seller_id=eq.${seller.id}&select=id,title,description,price_ringgit,file_path,active`, {
      method: 'PATCH',
      headers: { Prefer: 'return=representation' },
      body: JSON.stringify(f.out),
    });
    const rows = up.ok ? await up.json() : [];
    if (!rows.length) return send(res, 404, { error: 'That item was not found.' });
    return send(res, 200, { product: rows[0] });
  }

  res.setHeader('Allow', 'GET, POST, PATCH');
  return send(res, 405, { error: 'Method not allowed.' });
}
