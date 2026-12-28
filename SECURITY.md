# Security decisions (do not weaken)

**Current state:** accounts and payments are switched off (`ACCOUNTS_ENABLED = false` in `src/config.ts`),
every tweak is free, and the app makes no network connections (the CSP no longer lists Supabase).
The Supabase project `fixovsky-tweaks` is left in place for later. Rules 1 to 5 below apply the moment
accounts or payments return. To re-enable: set the flag, add the Supabase host back to `connect-src` and
`img-src` in `src-tauri/tauri.conf.json`, and set the `VITE_SUPABASE_*` build variables.

1. **Premium entitlements are written by the server only.** `public.entitlements` has a SELECT-own policy
   and no client INSERT/UPDATE/DELETE policy; client roles also hold SELECT-only table grants
   (migration `harden_table_grants`). Only Edge Functions using the service role may write it.
2. **Paystack payments are verified server-side.** The app never trusts a client-reported "payment succeeded".
   An Edge Function calls Paystack's verify endpoint with the secret key, checks reference, amount ($4.99 in the
   configured currency), status and user, then records the payment and grants the entitlement. Webhooks are
   signature-checked and de-duplicated through `webhook_events`.
3. **Row-level security is on for every table**, scoped to `auth.uid()`.
4. **Premium gating is enforced server-side.** UI hiding is a convenience. Premium-only rows are protected by
   RLS (for example `custom_profiles` inserts require an entitlement row), and premium actions must be checked
   again by server code.
5. **Secrets stay out of the app.** The client holds the Supabase URL and publishable key only. The service-role
   key and Paystack secret exist only as Edge Function secrets.
6. **Desktop hardening.** Strict CSP, a minimal Tauri capability set (`core:default` only), no shell/fs/http plugins.
   System changes happen only through audited Rust commands that record prior state so every tweak can be rolled back.
7. **Honesty rule.** Hardware readings must be real. Sample data exists only in the clearly bannered preview mode.

## Not built yet
- Edge Functions for Paystack initialize/verify/webhook (none deployed at the time of writing).
- Signup trigger that creates the `profiles` row.
- The Windows monitoring and tweak backend.
