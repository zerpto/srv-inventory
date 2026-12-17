# Zerpto inventory

| Folder | What |
| --- | --- |
| [`service/`](service) | The Rust service (Loco), service name `inventory`: the item catalogue, warehouses, stock and stock reports (only the item catalogue and warehouses are built so far). HTTP `4014`, gRPC `5014`. See its [README](service/README.md) |
| [`federation/`](federation) | Its federated frontend (port `3014`): the item and warehouse screens and an overview placeholder, which `web.app` shows once the extension is registered in IAM and enabled. The backend serves the extension's `manifest.yaml`, kept at the root of this repository. See its [README](federation/README.md) |

One git repository covers both. The CI workflows in `.github/` run inside `service/`.

## Docker

One image holds the backend and the frontend. It starts from two shared base images (see `infra.container` in the
monorepo): `ghcr.io/zerpto/baseimg-builder` for the build stages (toolchains, build settings and shared caches) and
`ghcr.io/zerpto/baseimg-runtime` for the final image (runtime packages, Node, the `node` user). The Dockerfile pulls
version `0.1.0` of both from the registry, so just build this image from the root of this repository:

```sh
docker build --secret id=GIT_AUTH_TOKEN -t zerpto/inventory:dev .                                   # fast
docker build --secret id=GIT_AUTH_TOKEN --build-arg PRODUCTION=true -t zerpto/inventory:<version> .  # release
```

Or use the [Makefile](Makefile) (`make help`):

```sh
make build-dev     # fast build, tag zerpto/inventory:dev
make build-prod    # release build, tag zerpto/inventory:<version> (from scripts/version.py)
```

Shared code comes from GitHub at the versions in `service/Cargo.lock` and `federation/pnpm-lock.yaml`. The GitHub
token comes from `GIT_AUTH_TOKEN` or the file `GIT_AUTH_TOKEN_FILE`.

The packages are private, so log in to the registry once (`docker login ghcr.io` with a token that can read packages).
To build on local bases instead, build them from `infra.container` (`docker buildx bake`, tagged `:dev`) and pass
`--build-arg BUILDER_IMAGE=zerpto/baseimg-builder:dev --build-arg RUNTIME_IMAGE=zerpto/baseimg-runtime:dev`.

| Build argument | Default | |
| --- | --- | --- |
| `PRODUCTION` | `false` | `true`: fully optimised binary (fat LTO, size), slower to compile. Leave it off for development and testing |
| `BUILDER_IMAGE` | `ghcr.io/zerpto/baseimg-builder:0.1.1` | The base image of the build stages |
| `RUNTIME_IMAGE` | `ghcr.io/zerpto/baseimg-runtime:0.1.0` | The base image of the final image |
| `BUILD_SHA` | | Commit id, compiled into the app's version and the Sentry release |
| `HTTP_PORT`, `GRPC_PORT`, `FRONTEND_PORT` | `80`, `50051`, `3030` | The image's default ports |

The ports can also be changed without a rebuild, when the container starts: set `PORT`, `GRPC_PORT` or
`FRONTEND_PORT` (for example `docker run -e PORT=4100 -p 4100:4100 …`).

The [Dockerfile](Dockerfile), [docker/](docker) and [Dockerfile.dockerignore](Dockerfile.dockerignore) are the same in
every service except the values under "The service" at the top of the Dockerfile (`SERVICE` and the three ports):
copy them to a new service and change those.

Downloads and compiled Rust dependencies are kept in BuildKit caches shared with the other services on the same
builder, so only what changed is fetched and compiled.

Cargo downloads `srv-core` and `contract-proto` at the tags in `service/Cargo.toml` (the same
`contract-proto` tag `srv-core` names), and
pnpm downloads `web-ui` and `web-sdk` within the ranges in `federation/package.json`. For private repositories, pass
`--secret id=GIT_AUTH_TOKEN`. The build uses `--locked` and `--frozen-lockfile`, so commit `service/Cargo.lock` and
`federation/pnpm-lock.yaml` up to date. It serves HTTP on 4014, gRPC on 5014 and the frontend on 3014. Postgres, Redis
and NATS run outside the container. Settings come from environment variables; those without a default are in
[service/config/production.yaml](service/config/production.yaml). Also set `EXTENSION_URL` to the frontend's public
address. The backend calls IAM and reference-data over gRPC: set `IAM_GRPC_URL` and
`REFERENCE_DATA_GRPC_URL`.

Merging the Set Version pull request (see "Commits and versions") and publishing the draft release it leaves, or publishing a GitHub release by hand with a version tag (`v1.2.3`), builds the optimised image (`PRODUCTION=true`) for
`linux/amd64` and `linux/arm64` and pushes it as `ghcr.io/<owner>/inventory`, tagged `1.2.3`, `1.2` and `latest`
([release-build.yaml](.github/workflows/release-build.yaml)). It needs:

- the repository secret `REPO_READ_TOKEN`, a token that can read `srv-core`, `contract-proto`, `web-ui` and `web-sdk`;
- read access to the packages `baseimg-builder` and `baseimg-runtime` (published by `infra.container`), granted in
  each package's settings;
- optionally the repository variable `BASE_IMAGE_TAG` to pin the base images to a version (default `0.1.1`).

The image layers are cached in the registry (`ghcr.io/<owner>/inventory-buildcache` (one tag per architecture)), so no run has to warm a cache
first. The build can also be started by hand on a tag (Actions → Build Docker Image → Run workflow).

## Commits and versions

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org), checked by
[`.githooks/commit-msg`](.githooks/commit-msg) with [Commitizen](https://commitizen-tools.github.io/commitizen/).
Install it (for example `brew install commitizen`) and enable the hook once per clone:

```sh
git config core.hooksPath .githooks
```

The repository has one version, in `federation/package.json`, `service/Cargo.toml`, `service/migration/Cargo.toml` and
`service/Cargo.lock` and `manifest.yaml`. `python3 scripts/version.py set 0.2.0` writes all of
them and `python3 scripts/version.py check` fails if they differ.

On GitHub, run the workflow [Set Version](.github/workflows/version.yaml) with the new version: it opens a pull
request on `main` from `release/v<version>`. Merging it makes [Tag Version](.github/workflows/tag.yaml) push the tag
`v<version>`. It also creates a draft GitHub release (generated notes; a version such as `0.2.0-rc.1` is marked as a pre-release). Publishing the draft starts [release-build.yaml](.github/workflows/release-build.yaml), which builds and publishes the image. The repository setting "Allow GitHub
Actions to create and approve pull requests" must be on, and CI does not start on that pull request by itself (close
and reopen it).
