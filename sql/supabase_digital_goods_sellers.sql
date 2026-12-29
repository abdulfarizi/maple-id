-- M-ID · digital goods marketplace: sellers (run after supabase_digital_goods.sql). Safe to run again.
-- Each seller brings their own DuitNow QR and their own phone webhook secret. Money goes straight to their QR.

create extension if not exists pgcrypto;

create table if not exists public.sellers (
  id uuid primary key default gen_random_uuid(),
  slug text not null unique,
  display_name text not null,
  qr_url text not null,
  webhook_secret_hash text not null unique,   -- sha256 of the seller's webhook secret; the secret itself is never stored
  approved boolean not null default false,
  created_at timestamptz not null default now()
);

-- No public policy on sellers: the server reads them with the service role, so the hash never reaches the browser.
alter table public.sellers enable row level security;

alter table public.products add column if not exists seller_id uuid references public.sellers(id);
alter table public.orders add column if not exists seller_id uuid references public.sellers(id);
alter table public.payment_events add column if not exists seller_id uuid references public.sellers(id);

-- Amounts must be unique per seller (two sellers may both have a pending RM 10.37).
drop index if exists public.orders_pending_amount;
create unique index if not exists orders_pending_amount
  on public.orders (seller_id, amount_cents) where status = 'pending';

-- ---------------------------------------------------------------
-- Owner's seller row (test with your own QR first). Replace the three values, then run this once:
--
-- insert into public.sellers (slug, display_name, qr_url, webhook_secret_hash, approved)
-- values ('maple', 'Maple', 'https://YOUR-DOMAIN/assets/duitnow-qr.png',
--         encode(digest('YOUR_WEBHOOK_SECRET', 'sha256'), 'hex'), true);
--
-- update public.products set seller_id = (select id from public.sellers where slug = 'maple')
--   where seller_id is null;
--
-- The raw secret is only typed here and in your phone app. Delete this query from the editor history afterwards if you prefer.
-- ---------------------------------------------------------------
