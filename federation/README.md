# Inventory frontend

The pluggable frontend of the inventory service: an extension for the web app (`web.app`) to load at
run time. The theme and components come from [`@zerpto/ui`](../../web.ui). The backend is in
[`../service`](../service).

It has the item catalogue and warehouse screens and a placeholder overview page, in English and
Bahasa Indonesia. It has no stock screens. The manifest declares the `inventory.*` permissions and
three menu entries: **Items** in the Catalog group, and **Overview** and **Warehouses** in the
Inventory group.

| Path                              | Screen                                                  | Permission to show it                |
| --------------------------------- | ------------------------------------------------------- | ------------------------------------ |
| `/inventory`                      | Overview (placeholder)                                  | `inventory.stock.read`               |
| `/inventory/items`                | Item list, with search and filters                      | `zerpto.inventory.items.read`        |
| `/inventory/items/{id}`           | The list with the item in a side panel                  | `zerpto.inventory.items.read`        |
| `/inventory/items/new`            | New item                                                | `zerpto.inventory.items.manage`      |
| `/inventory/items/{id}/edit`      | Edit an item                                            | `zerpto.inventory.items.manage`      |
| `/inventory/warehouses`           | Warehouse list, active or archived (`?status=archived`) | `zerpto.inventory.warehouses.read`   |
| `/inventory/warehouses/{id}`      | The list with the warehouse in a side panel             | `zerpto.inventory.warehouses.read`   |
| `/inventory/warehouses/new`       | New warehouse                                           | `zerpto.inventory.warehouses.manage` |
| `/inventory/warehouses/{id}/edit` | Edit a warehouse (name and address)                     | `zerpto.inventory.warehouses.manage` |

The item screens were ported from `web.app`. They call `/v1/catalog/items` and, for the form's
selects and names, this service's warehouses, `/v1/accounting/accounts`, `/v1/tax-rates` (neither
has a deployed backend yet) and `/v1/iam/tenant` (base currency). A failed lookup only disables its
field. No default tax can be set yet, because the service refuses one.

The warehouse screens were ported from `web.app`, which no longer has its own. They call `/v1/inventory/warehouses` and, for the address dropdowns,
reference-data's `/v1/ref/regions` (see
[Service dependencies](../service/README.md#service-dependencies)). The side panel takes its width
variables and slide animations from the web app.

**`web.app` shows it only after the extension is registered and enabled.** See
[How the web app finds it](#how-the-web-app-finds-it).

One **Next.js 16** app serves everything on **one port, 3014**:

| URL                                         | What                                                |
| ------------------------------------------- | --------------------------------------------------- |
| <http://localhost:3014/>                    | Index page listing these URLs                       |
| <http://localhost:3014/manifest.yaml>       | The extension's manifest                            |
| <http://localhost:3014/mf/mf-manifest.json> | Module Federation manifest, the manifest's `remote` |
| `http://localhost:3014/mf/static/...`       | Remote entry, chunks and stylesheets                |

Next.js cannot expose Module Federation modules itself, so the federated UI in `remote/` is built
by **Rsbuild** (Module Federation 2.0) into `public/mf/`, which Next.js serves as static files. That
output is generated and gitignored.

The contract between host and extension (props, shared libraries, CSS scoping) is defined in
`web.ui`: read [its README](../../web.ui/README.md) and `src/extension.ts`. It is not repeated here.

## Set up and run

Needs Node 22.12 or later and pnpm. `@zerpto/ui` and `@zerpto/sdk` (the API client) are downloaded
from GitHub by `pnpm install`, within the ranges in `package.json`.

```bash
pnpm install
pnpm dev                      # for web.app, http://localhost:3014
pnpm dev:standalone           # alone, with a mock host, same address
pnpm build && pnpm start      # production
```

| Command                                       | What                                                               |
| --------------------------------------------- | ------------------------------------------------------------------ |
| `pnpm dev`                                    | Builds the remote, rebuilds it on change, and runs `next dev`      |
| `pnpm build`                                  | `public/mf/` (Rsbuild), then `next build`                          |
| `pnpm start`                                  | `next start` on what `pnpm build` made                             |
| `pnpm dev:standalone`                         | Rsbuild dev server with the mock host                              |
| `pnpm build:standalone`, `preview:standalone` | The mock host as a static site in `dist-standalone/`, and serve it |
| `pnpm typecheck`, `pnpm format:check`         | Checks                                                             |

- The remote is **always a production build**, so a `next dev` and a production web app can both
  load it. There is no hot reload inside the web app: after a change under `remote/`, reload the
  page. Use the standalone run for hot reload.
- The servers use the same port, so run one at a time. `pnpm dev` and `pnpm build` also write the
  same folders; run `pnpm build` again before `pnpm start`.
- Rsbuild prints a Module Federation warning that CORS options are not set. With `pnpm dev`, CORS
  is set in `proxy.ts`, not by an Rsbuild server.

### Standalone mock host

`remote/standalone/` stands in for the web app, with switches for language and dark mode. It passes
every permission of the manifest, and its platform API keeps items, warehouses, a small region
tree, accounts and a tenant in memory, answering `404` to everything else (`mock-api.ts`). It runs
on Rsbuild alone, without Next.js. It is never part of the build for the host, and `dist-standalone/`
must never be deployed for the web app.

## Settings

The port is `port` in [`extension.json`](extension.json). Override it with the `PORT` environment
variable (`PORT=3117 pnpm dev`), not in `.env`. The rest is in [`.env.example`](.env.example),
read when the server starts (no rebuild needed):

| Variable        | Default                   | What                                                           |
| --------------- | ------------------------- | -------------------------------------------------------------- |
| `EXTENSION_URL` | `http://localhost:<port>` | Public address of this app; builds the URLs in `manifest.yaml` |
| `WEB_APP_URL`   | `http://localhost:3000`   | The one origin allowed (CORS) to load the remote               |

## How the web app finds it

`inventory` is a first-party extension that is **not core** (`CORE_KEYS` in
`srv.iam/service/src/extensions/manifest_check.rs`): it is registered and approved once for the
platform, and each company can then enable or disable it. While it is disabled, its menu entry is
gone and IAM grants none of its permissions.

```bash
IAM=http://localhost:4001

# 1. Register (platform operator). Note `data.id` in the answer.
curl -X POST "$IAM/v1/iam/extensions" \
  -H "X-Platform-Key: $PLATFORM_API_KEY" -H "Content-Type: application/json" \
  -d '{"manifest_url":"http://localhost:3014/manifest.yaml"}'

# 2. Approve (platform operator).
curl -X POST "$IAM/v1/iam/extensions/$ID/approve" -H "X-Platform-Key: $PLATFORM_API_KEY"

# 3. Enable for a workspace: a user with `iam.extensions.manage`
#    (or use Settings, Extensions in the web app).
curl -X POST "$IAM/v1/iam/extensions/$ID/enable" -H "Authorization: Bearer $ACCESS_TOKEN"
```

IAM's `EXTENSION_ALLOWED_HOSTS` must list the manifest's host when it is plain HTTP. IAM does not
check `X-Platform-Key` on these operator routes at present (a TODO in its controller). Companies
created after the approval start with the extension enabled; existing ones enable it in step 3.
Roles other than owners need the permissions granted. After changing `manifest.yaml`,
`extension.json`, the version or `EXTENSION_URL`, refresh and approve again. The `key` cannot
change.

## Layout

```
extension.json              key (also written in manifest.yaml), route, port
manifest.yaml               manifest template (${route}, ${remote} ...); key written out
app/manifest.yaml/          fills and serves it
app/page.tsx                index page
proxy.ts                    CORS for /manifest.yaml and /mf/*
lib/config.ts               public URL and web app origin
rsbuild.config.ts           builds remote/ into public/mf/, or the standalone mock host
scripts/run.mjs             runs the processes of pnpm dev and pnpm start
remote/Routes.tsx           the exposed module: providers and page switch
remote/host.tsx             the host's props and the texts, for the screens
remote/api/                 SDK clients over apiFetch, queries, errors
remote/components/          parts of the screens (what @zerpto/ui does not have)
remote/lib/                 form, address and URL helpers
remote/router.ts            app paths and path matching
remote/messages.ts          every text, en and id
remote/permissions.ts       the permission keys of the manifest
remote/pages/               one file per page
remote/hosted.ts            entry of the build for the host
remote/standalone/          mock host (never part of the hosted build)
```

## Writing pages

- `Routes` receives the whole pathname in `path`. Add a page in `router.ts` and `Routes.tsx`.
- Navigate with the `Link` and `navigate` props, never `window.location`.
- Do not add a `UiProvider` or `ExtensionScope` outside `remote/standalone/`: the host provides both.
- Call the platform API with the `apiFetch` prop only. Do not set `Authorization`. Show failures
  with `QueryError`. A new endpoint also needs a canned answer in `remote/standalone/mock-api.ts`.
- Permissions only hide controls; the service enforces access. The keys are in `permissions.ts`.
- Every text goes in `messages.ts` in both languages.
- The host's React and `@zerpto/ui` are used at run time, whatever versions are installed here.
- A portal you render yourself needs `useExtensionScope()`; see the `web.ui` README for this and the
  other CSS rules.

## Deploy

Run `pnpm build`, then `pnpm start` with `EXTENSION_URL=https://<public address>` and
`WEB_APP_URL=<web app origin>`. Don't let a proxy or CDN cache `mf-manifest.json` and
`manifest.yaml` for long; the files under `mf/static/` carry content hashes.
