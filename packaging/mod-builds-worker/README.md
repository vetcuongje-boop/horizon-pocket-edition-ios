# Horizon PE's mod builds: setting the service up

This is what lets a player tap **Build** in the game and get the app with their mods, with no
GitHub account of their own. You set it up once. It takes three steps and about ten minutes, and
all three can be done in a phone's browser.

It is free: one small Cloudflare Worker on Cloudflare's free plan. It keeps no accounts and no
record of who asked for what.

## Step 1. Make a GitHub token

The service starts builds with a token that can do that and nothing else.

1. Open <https://github.com/settings/personal-access-tokens/new>.
2. **Repository access**: choose *Only select repositories* and pick this repository.
3. **Permissions > Repository permissions > Actions**: choose *Read and write*. Leave the rest.
4. Tap **Generate token** and copy it. It is shown once.

## Step 2. Put the service on Cloudflare

1. Tap this button (it asks you to sign in to Cloudflare, or to make a free account):

   [![Deploy to Cloudflare](https://deploy.workers.cloudflare.com/button)](https://deploy.workers.cloudflare.com/?url=https://github.com/vetcuongje-boop/horizon-pocket-edition-ios/tree/main/packaging/mod-builds-worker)

2. Cloudflare asks to connect your GitHub account. Allow it. It keeps its own copy of this folder
   there, as a small new repository.
3. Where it asks for **GITHUB_TOKEN**, paste the token from step 1. Leave everything else as it is.
4. Tap **Deploy**. When it finishes it shows the service's address, like
   `https://horizon-pe-mod-builds.your-name.workers.dev`. Copy it.

To check it, open that address in a browser. It answers
`{"service":"horizon-pe-mod-builds","api":1}`.

## Step 3. Tell the app where the service is

1. In this repository on GitHub: **Settings > Secrets and variables > Actions > Variables**.
2. **New repository variable**. Name: `HORIZON_MOD_BUILDS_URL`. Value: the address from step 2,
   with no slash at the end.

That is all. Every app built after this has the Build button, including the builds the service
itself starts. An app built before it shows no Build button and says it has no build service.

## Good to know

- A build takes about 5 minutes with the mod builder (below) and about half an hour without it.
  One that waits for a machine is told how many builds are ahead of it, and the app says so.
- A build is kept 90 days. Asking for the same mods again within that time gives the same build
  at once, to anyone.
- The player who started a build can stop it while nobody else waits for the same build
  (`POST /v1/build/<key>/cancel`). The app asks until the answer is final: a build GitHub does
  not list yet answers `again`, asking twice is safe, one GitHub has not stopped half a minute
  after is stopped by force, one stopped is never started again, and the same mods asked for
  again at once are a new build.
- The service builds at a release's tag, so it works for apps of a published release (1.1.0 or
  newer), not for test builds made from a branch.
- Limits: 6 new builds a day for one device, 300 a day for everyone, 24 mods in a build. They are
  the numbers in `wrangler.toml`.
- The service's records (the daily counters, who asked for a build) are kept by a Durable Object
  with its own SQLite store (`LEDGER`, class `Ledger`), which the first deploy makes by itself.
  Cloudflare's free plan takes 100,000 writes a day there; KV, where they were kept before, takes
  1,000, which a busy day of builds ran out of (each build writes seven records), and then every
  build was refused until midnight UTC. KV (`LIMITS`) is still read until 2026-12-05, for what it
  held from before the move.
- What Cloudflare runs is `entry.js`: it hands over the Worker and `Ledger` alone, not the other
  things `worker.js` exports for its tests.
- `REPO` in `wrangler.toml` is this fork, `vetcuongje-boop/horizon-pocket-edition-ios`, and the
  button above deploys from it: the service starts this fork's `mod-build` at this fork's release
  tags (`v1.1.5-shared-worlds-mods`). From another fork, set `REPO` to `you/your-fork` before
  step 2, and use your fork's address in the button's link.
- A release's tag must stay: an app of a version whose tag was deleted is answered "This app's
  version has no builds with mods".
- In Vietnamese: [HUONG-DAN.md](HUONG-DAN.md).

## If something goes wrong

| What the game says | What to do |
|---|---|
| "The build service is not set up" | Step 2 was not finished, or the token was left empty |
| "GitHub did not start the build (401)" or "(403)" | The token expired or lacks *Actions: Read and write*: make a new one (step 1) and put it in the Worker's settings on Cloudflare, under **Variables and Secrets** |
| "This app's version has no builds with mods" | The app is older than 1.1.0, or its release tag was deleted |
| "This device has started 6 builds today" | The daily limit; tomorrow there are more |
| "KV put() limit exceeded for the day" | A Worker from before 2026-12-02, whose records were in KV: update it (copy `worker.js`, `entry.js`, `wrangler.toml`'s `main`, Durable Object and migration lines) |
| "... can't be built into the app" | That mod changes the game's own code, which no build from the catalog does. Turn it off on the Mods page and build again |
| "The build failed at: ..." | The build itself failed. It is on this repository's **Actions** page, under **mod-build** |
| "GitHub had no machine free for the build" | GitHub's Macs were all busy, three times in a row (the service starts such a build again by itself twice). Build again later |

To turn the service off, delete the Worker in Cloudflare's dashboard and delete the token on
GitHub. The game then says the service can't be reached; nothing else changes.

## From a computer instead

Step 2 can also be done in a terminal, in this folder, with Node.js installed:

```sh
npx wrangler login
npx wrangler secret put GITHUB_TOKEN
npx wrangler deploy
```

The second command asks for the token. The third prints the service's address.

## The mod builder

The service can start two workflows. `mod-build.yml`, at the release's tag, compiles the whole
game for every build (25 to 45 minutes of a Mac). `mod-builder.yml`, on a branch, compiles a
release's game once and after that only the mods (`docs/ios.md`, "The mod builder").

Which one builds a release is the repository's own word: the file
`packaging/ios/mod-builder.json` on its main branch.

```json
{ "ref": "main", "tags": ["v1.1.1", "v1.1.1-shared-worlds", "v1.1.1-shared-worlds-mods"] }
```

- `ref`: the branch `mod-builder.yml` is run on. `tags`: the releases it builds.
- `from_tag` (if there is one): those of `tags` whose builds run `mod-builder.yml` from the
  release's own tag instead of `ref`, for a release newer than the branch's builder (the next
  version, tried before it is on main). Each must be in `tags`, or the file does not read.
- No file, a file that does not read, or a release it does not name: `mod-build.yml`, as before.
- The service reads the file at most every two minutes. Take a tag out (or delete the file) and
  the builder is off for it within minutes; builds already under way finish.
- If GitHub will not start the builder, the service starts `mod-build.yml` for that build.

### Older-format mods

A release's own `packaging/ios/older-mods.json` (read at its tag, at most every ten minutes) lists the
older-format mods it builds, each in one version, and how: `fast` (the builder, about 5 minutes)
or `full` (the whole game compiled). The service takes those mods beside the catalog's
(`packaging/ios/catalog-buildable.json`), refuses one asked for in another version, and sends a
build with any `full` mod to `mod-build.yml` at the release's tag, whatever `mod-builder.json`
says: one such mod makes the whole build the long one.
- A build has the same key and the same file name whichever workflow made it, so a build one of
  them finished is the other's too.

## For developers

`node --test worker.test.mjs` runs the Worker against a pretend GitHub. Against the real one:

```sh
curl -s -X POST https://<address>/v1/build \
  -d '{"tag":"v1.1.0","mods":["zoom@1.0.0"],"device":"0123456789abcdef0123456789abcdef"}'
curl -s https://<address>/v1/build/<the key it answered with>
```
