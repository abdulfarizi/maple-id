// Sends transactional email through Resend (https://resend.com). Server-only.
// Needs RESEND_API_KEY and MAIL_FROM (e.g. "M-ID <orders@yourdomain.com>") in Vercel env vars.
// Failures never stop an order: sendMail returns false and the caller carries on.
const KEY = process.env.RESEND_API_KEY;
const FROM = process.env.MAIL_FROM;

export function esc(s) {
  return String(s == null ? '' : s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
}

export async function sendMail({ to, subject, html }) {
  if (!KEY || !FROM || !to) return false;
  try {
    const r = await fetch('https://api.resend.com/emails', {
      method: 'POST',
      headers: { Authorization: `Bearer ${KEY}`, 'Content-Type': 'application/json' },
      body: JSON.stringify({ from: FROM, to: [to], subject, html }),
    });
    return r.ok;
  } catch {
    return false;
  }
}
