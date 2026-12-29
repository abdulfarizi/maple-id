-- M-ID · digital goods shop (run once in Supabase → SQL editor). Safe to run again.

-- Products you sell. file_path points to a file in the private 'digital-goods' bucket.
create table if not exists public.products (
  id uuid primary key default gen_random_uuid(),
  title text not null,
  description text not null default '',
  price_ringgit integer not null check (price_ringgit > 0),
  file_path text not null,
  active boolean not null default true,
  created_at timestamptz not null default now()
);

-- One row per buyer order. amount_cents is the exact amount the buyer must pay (price + a unique sen).
create table if not exists public.orders (
  id uuid primary key default gen_random_uuid(),
  product_id uuid not null references public.products(id),
  buyer_name text not null,
  buyer_email text not null,
  amount_cents integer not null,
  status text not null default 'pending' check (status in ('pending', 'paid', 'expired')),
  expires_at timestamptz not null default (now() + interval '30 minutes'),
  paid_at timestamptz,
  created_at timestamptz not null default now()
);

-- Only one unpaid order may hold a given amount at a time, so an incoming payment matches exactly one order.
create unique index if not exists orders_pending_amount
  on public.orders (amount_cents) where status = 'pending';

-- Log of every payment notification the phone forwards, matched or not.
create table if not exists public.payment_events (
  id uuid primary key default gen_random_uuid(),
  raw_text text not null,
  amount_cents integer,
  matched_order_id uuid references public.orders(id),
  created_at timestamptz not null default now()
);

-- Row level security: the public may read active products only.
-- Orders and payment events are touched only by the server (service role), which bypasses RLS.
alter table public.products enable row level security;
alter table public.orders enable row level security;
alter table public.payment_events enable row level security;

drop policy if exists "products public read" on public.products;
create policy "products public read" on public.products
  for select using (active = true);

-- Private bucket for the files you sell. Nobody can read it directly; the server issues short-lived links.
insert into storage.buckets (id, name, public)
values ('digital-goods', 'digital-goods', false)
on conflict (id) do update set public = false;
