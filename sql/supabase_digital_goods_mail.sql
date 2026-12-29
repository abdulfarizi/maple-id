-- M-ID · order emails (run after supabase_digital_goods_sellers.sql). Safe to run again.
-- Each seller can have a contact email. It receives a notice for every new order and every paid order.
alter table public.sellers add column if not exists contact_email text;

-- To set the owner's address, run once (replace the email):
-- update public.sellers set contact_email = 'you@example.com' where slug = 'maple';
