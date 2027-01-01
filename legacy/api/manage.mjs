// /api/manage — the signed-in seller manages their own marketplace items.
// GET                 → this seller's items
// POST                → add an item   { title, description, price_ringgit, file_path }
// PATCH ?id=<uuid>    → edit an item  { title, description, price_ringgit, active }
// Every call needs the seller's Supabase login token: Authorization: Bearer <token>.
// The seller is found from sellers.user_id, so only the owner can change their own items.
import { sb, send, readBody, SB_URL, SB_SERVICE_KEY } from './_shop-core.mjs';

const UUID = /^[0-9a-f-]{36}$/i;
const FILE_RE = /^[A-Za-z0-9][A-Za-z0-9._ \-\/]{0,200}$/;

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

  const sr = await sb(`/rest/v1/sellers?user_id=eq.${user.id}&approved=eq.true&select=id,slug,display_name`);
  const sellers = sr.ok ? await sr.json() : [];
  const seller = sellers[0];
  if (!seller) return send(res, 403, { error: 'Your seller account is not set up.' });

  const id = String(new URL(req.url, 'http://x').searchParams.get('id') || '');

  if (req.method === 'GET') {
    const r = await sb(`/rest/v1/products?seller_id=eq.${seller.id}&select=id,title,description,price_ringgit,file_path,active,created_at&order=created_at.desc`);
    if (!r.ok) return send(res, 503, { error: 'Could not load your items.' });
    return send(res, 200, { seller, products: await r.json() });
  }

  if (req.method === 'POST') {
    const b = await readBody(req);
    if (!b) return send(res, 400, { error: 'Bad request body.' });
    const f = cleanFields(b);
    if (f.error) return send(res, 400, { error: f.error });
    const title = f.out.title;
    const filePath = String(b.file_path || '').trim();
    if (!title) return send(res, 400, { error: 'Give the item a title.' });
    if (!FILE_RE.test(filePath) || filePath.includes('..')) return send(res, 400, { error: 'Upload a file first.' });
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
    if (!UUID.test(id)) return send(res, 400, { error: 'Unknown item.' });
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
