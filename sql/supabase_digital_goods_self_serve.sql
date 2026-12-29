-- M-ID · self-serve sellers (already run in Supabase)
-- Other sellers accept orders by hand and are contacted on WhatsApp. Only the owner's shop has a QR + webhook.

-- WhatsApp number for buyers to reach a seller
alter table public.sellers add column if not exists contact_phone text;

-- True when the signed-in user owns an approved shop. Security definer so it can read sellers under RLS.
create or replace function public.is_seller() returns boolean
language sql stable security definer set search_path = public
as $$ select exists (select 1 from public.sellers s where s.user_id = auth.uid() and s.approved) $$;

-- A seller can only upload digital goods into their own folder (<user id>/...)
drop policy if exists "seller uploads digital goods" on storage.objects;
create policy "seller uploads digital goods" on storage.objects for insert to authenticated
  with check (bucket_id = 'digital-goods' and (storage.foldername(name))[1] = auth.uid()::text and public.is_seller());
