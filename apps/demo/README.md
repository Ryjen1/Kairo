# kairo public replay

`/demo` shows three illustrative policy outcomes. The replay runs in the
browser with no sign-in, wallet, credentials, database, or live tool calls.

**Try the live agent** opens the published read-only agent in Aomi staging
in a separate tab. Ask for Aerodrome positions on Base or an unsaved draft.
The live agent does not evaluate policies or submit transactions. The demo
does not embed Aomi or proxy its requests.

Build with Node.js 24 and the pinned pnpm version:

```sh
cd apps/demo
pnpm install --frozen-lockfile
pnpm build
```

The build checks that `out/` contains only the replay pages and their static
assets. Use `pnpm dev` to play the demo locally.

The `kairo` Vercel project uses `apps/demo` as its root, excludes sources
outside that directory, and serves only `out/` with clean URLs. No environment
variables are required. Do not deploy the legacy `apps/web` API with this demo.
