// Shared helpers for the digital goods marketplace. Server-only: uses the service role key from Vercel env vars.
// Never import this from browser code and never commit the key.
import { createHash } from 'node:crypto';

export const SB_URL = process.env.SUPABASE_URL;
export const SB_SERVICE_KEY = process.env.SUPABASE_SERVICE_ROLE_KEY;

export function sha256Hex(s) {
  return createHash('sha256').update(String(s)).digest('hex');
}

export function send(res, status, body) {
  res.statusCode = status;
  res.setHeader('Content-Type', 'application/json; charset=utf-8');
  res.setHeader('Cache-Control', 'no-store');
  res.end(JSON.stringify(body));
}

export async function readBody(req) {
  if (req.body && typeof req.body === 'object') return req.body;
  if (typeof req.body === 'string') { try { return JSON.parse(req.body || '{}'); } catch { return null; } }
  let raw = '';
  for await (const chunk of req) raw += chunk;
  try { return JSON.parse(raw || '{}'); } catch { return null; }
}

export function sb(path, init = {}) {
  return fetch(`${SB_URL}${path}`, {
    ...init,
    headers: {
      apikey: SB_SERVICE_KEY,
      authorization: `Bearer ${SB_SERVICE_KEY}`,
      'content-type': 'application/json',
      ...(init.headers || {}),
    },
  });
}

// Short-lived download link for a file in the private bucket. Returns '' if it can't be made.
export async function signFileUrl(filePath, seconds = 300) {
  if (!filePath) return '';
  const r = await fetch(`${SB_URL}/storage/v1/object/sign/digital-goods/${filePath.split('/').map(encodeURIComponent).join('/')}`, {
    method: 'POST',
    headers: { apikey: SB_SERVICE_KEY, authorization: `Bearer ${SB_SERVICE_KEY}`, 'content-type': 'application/json' },
    body: JSON.stringify({ expiresIn: seconds }),
  });
  const d = r.ok ? await r.json() : null;
  return d && d.signedURL ? `${SB_URL}/storage/v1${d.signedURL}` : '';
}

// Mark pending orders past their deadline as expired, so their amounts can be reused.
export async function expireOldOrders() {
  await sb(`/rest/v1/orders?status=eq.pending&expires_at=lt.${encodeURIComponent(new Date().toISOString())}`, {
    method: 'PATCH',
    headers: { Prefer: 'return=minimal' },
    body: JSON.stringify({ status: 'expired' }),
  });
}

export function ringgitText(cents) {
  return `RM ${(cents / 100).toFixed(2)}`;
}
