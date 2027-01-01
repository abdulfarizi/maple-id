-- Group chats and call signaling for the Rust M-ID port.
-- Applied as migration mid_groups_and_calls.

create table if not exists public.mid_groups (
  id uuid primary key default gen_random_uuid(),
  name text not null check (char_length(name) between 1 and 60),
  owner uuid not null,
  created_at timestamptz not null default now()
);
create table if not exists public.mid_group_members (
  group_id uuid not null references public.mid_groups(id) on delete cascade,
  user_id uuid not null,
  slug text not null default '',
  name text not null default 'Member',
  primary key (group_id, user_id)
);
create table if not exists public.mid_group_messages (
  id uuid primary key default gen_random_uuid(),
  group_id uuid not null references public.mid_groups(id) on delete cascade,
  sender uuid not null,
  sender_slug text not null default '',
  sender_name text not null default 'Member',
  body text not null check (char_length(body) between 1 and 1000),
  created_at timestamptz not null default now()
);
create index if not exists mid_group_messages_idx on public.mid_group_messages (group_id, created_at);
create table if not exists public.mid_call_signals (
  id uuid primary key default gen_random_uuid(),
  room text not null check (char_length(room) between 1 and 120),
  sender uuid not null,
  kind text not null check (kind in ('ring','offer','answer','ice','hangup')),
  payload jsonb not null default '{}'::jsonb,
  created_at timestamptz not null default now()
);
create index if not exists mid_call_signals_room_idx on public.mid_call_signals (room, created_at);

create or replace function public.mid_in_group(g uuid) returns boolean
language sql stable security definer set search_path = public as
$$ select exists (select 1 from public.mid_group_members where group_id = g and user_id = auth.uid()) $$;

alter table public.mid_groups enable row level security;
alter table public.mid_group_members enable row level security;
alter table public.mid_group_messages enable row level security;
alter table public.mid_call_signals enable row level security;

grant select, insert on public.mid_groups to authenticated;
grant select, insert, delete on public.mid_group_members to authenticated;
grant select, insert on public.mid_group_messages to authenticated;
grant select, insert, delete on public.mid_call_signals to authenticated;

drop policy if exists "group read" on public.mid_groups;
create policy "group read" on public.mid_groups for select to authenticated using (public.mid_in_group(id) or owner = auth.uid());
drop policy if exists "group create" on public.mid_groups;
create policy "group create" on public.mid_groups for insert to authenticated with check (owner = auth.uid());

drop policy if exists "member read" on public.mid_group_members;
create policy "member read" on public.mid_group_members for select to authenticated using (public.mid_in_group(group_id) or user_id = auth.uid());
drop policy if exists "member add" on public.mid_group_members;
create policy "member add" on public.mid_group_members for insert to authenticated
  with check (user_id = auth.uid() or exists (select 1 from public.mid_groups g where g.id = group_id and g.owner = auth.uid()));

drop policy if exists "group msg read" on public.mid_group_messages;
create policy "group msg read" on public.mid_group_messages for select to authenticated using (public.mid_in_group(group_id));
drop policy if exists "group msg send" on public.mid_group_messages;
create policy "group msg send" on public.mid_group_messages for insert to authenticated
  with check (sender = auth.uid() and public.mid_in_group(group_id));

drop policy if exists "call read" on public.mid_call_signals;
create policy "call read" on public.mid_call_signals for select to authenticated using (
  position(auth.uid()::text in room) > 0
  or (room like 'group:%' and public.mid_in_group(substr(room, 7)::uuid))
);
drop policy if exists "call send" on public.mid_call_signals;
create policy "call send" on public.mid_call_signals for insert to authenticated with check (sender = auth.uid());
drop policy if exists "call clear" on public.mid_call_signals;
create policy "call clear" on public.mid_call_signals for delete to authenticated using (sender = auth.uid());
