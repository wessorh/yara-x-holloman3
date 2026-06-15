# Publishing the Holloman3 Cask

## Publishing Targets

The holloman3 crate is published to two locations:

| Target | URL | Purpose |
|--------|-----|---------|
| **GitHub** | `https://github.com/wessorh/yara-x-holloman3` | Source code, releases, issue tracking |
| **cask.io** | `https://cask.io/crates/holloman3` | Crate distribution registry |

## Prerequisites

- Rust toolchain 1.80+ (`rustup update`)
- A GitHub account with push access to `wessorh/yara-x-holloman3`
- A cask.io account with a verified API token
- `gh` CLI installed and authenticated (`gh auth login`)

## Step 1: Verify the Package

```bash
cd tools/holloman3
cargo package --no-verify
```

This creates `target/package/holloman3-3.0.0.crate`. Inspect the contents:

```bash
tar tzf target/package/holloman3-3.0.0.crate
```

Expected output:
```
holloman3-3.0.0/
├── Cargo.toml
├── Cargo.lock
├── README.md
├── INTEGRATION.md
├── PATENTS.md              # patent grant summary (Apache 2.0 §3)
├── LICENSE                 # Apache 2.0 full text
└── src/
    ├── lib.rs
    ├── hilbert.rs
    ├── lanczos.rs
    └── avx2.rs
```

## Step 2: Verify the Build

```bash
cargo build --release
cargo test --release
```

All tests must pass.

## Step 3: Verify Copyright Headers

```bash
grep -r "Copyright (c) Support Intelligence" src/ Cargo.toml README.md LICENSE
```

## Step 4: Create the Cask Distribution File

The `.cask` file is a renamed `.crate` archive for distribution via cask.io:

```bash
cp target/package/holloman3-3.0.0.crate dist/holloman3-3.0.0.cask
sha256sum dist/holloman3-3.0.0.cask > dist/holloman3-3.0.0.cask.sha256
```

## Step 5: Publish to GitHub

### First-time setup

```bash
# From the holloman3 directory, initialize a standalone repo
cd tools/holloman3
git init
git remote add origin git@github.com:wessorh/yara-x-holloman3.git
```

### Create a GitHub Release

```bash
# Tag the release
git tag v3.0.0

# Create the release with assets
gh release create v3.0.0 \
    --title "holloman3 v3.0.0" \
    --notes "## holloman3 v3.0.0

Content fingerprinting via Hilbert curve mapping and Lanczos-3 downsampling.

- 16-byte fingerprints for file identification, clustering, and deduplication
- AVX2-accelerated on x86_64
- Zero dependencies
- Exact output match with holloman5 C reference implementation

### Installation

\`\`\`toml
[dependencies]
holloman3 = \"3.0.0\"
\`\`\`

### Assets
- \`holloman3-3.0.0.cask\` — crate package for cask.io
- \`holloman3-3.0.0.cask.sha256\` — SHA-256 checksum
" \
    dist/holloman3-3.0.0.cask \
    dist/holloman3-3.0.0.cask.sha256

# Push everything
git push --tags origin main
```

## Step 6: Publish to cask.io

```bash
# Login to cask.io
cask login --token $CASK_IO_TOKEN

# Publish the cask
cask publish dist/holloman3-3.0.0.cask
```

The crate will be available at `https://cask.io/crates/holloman3`.

### cask.io API (manual upload)

If the CLI is unavailable, upload via the API:

```bash
curl -X PUT "https://cask.io/api/v1/crates/holloman3/3.0.0" \
    -H "Authorization: Bearer $CASK_IO_TOKEN" \
    -F "cask=@dist/holloman3-3.0.0.cask" \
    -F "sha256=@dist/holloman3-3.0.0.cask.sha256"
```

## Step 7: Update Web Distribution (plan10.org)

The plan10.org crates page serves as a download mirror:

```bash
# Update the dist files
cp dist/holloman3-3.0.0.cask dist/plan10.org/crates/holloman3/3.0.0/
cp dist/holloman3-3.0.0.cask.sha256 dist/plan10.org/crates/holloman3/3.0.0/

# Deploy to the web server
rsync -avz dist/plan10.org/ user@plan10.org:/var/www/plan10.org/
```

## Post-Publish

- Verify the GitHub release at `https://github.com/wessorh/yara-x-holloman3/releases`
- Verify the cask.io page at `https://cask.io/crates/holloman3`
- Verify the plan10.org mirror at `https://plan10.org/crates/holloman3/3.0.0/`
- Monitor download statistics on both platforms

## Consuming the Published Cask

### From cask.io (recommended)

```toml
[dependencies]
holloman3 = "3.0.0"
```

With the cask.io registry configured in `.cargo/config.toml`:

```toml
[registries]
cask-io = { index = "https://cask.io/index" }
```

### From GitHub Releases

```bash
curl -LO https://github.com/wessorh/yara-x-holloman3/releases/download/v3.0.0/holloman3-3.0.0.cask
sha256sum -c holloman3-3.0.0.cask.sha256
tar xzf holloman3-3.0.0.cask
cd holloman3-3.0.0
cargo build --release
```

### From plan10.org (mirror)

```bash
curl -O https://plan10.org/crates/holloman3/3.0.0/holloman3-3.0.0.cask
sha256sum -c holloman3-3.0.0.cask.sha256
tar xzf holloman3-3.0.0.cask
cd holloman3-3.0.0
cargo build --release
```

## Troubleshooting

**"gh release create" fails with 422**
→ The tag may already exist. Delete it with `git tag -d v3.0.0` and retry,
or use a new version number.

**"cask publish" fails with 403**
→ Run `cask login` with your cask.io token first.

**"cargo package" fails with uncommitted changes**
→ Commit all changes, or use `--allow-dirty` for testing only (never for
the actual publish).

**Tests fail on non-AVX2 hardware**
→ The fingerprint tests require AVX2. On other architectures, `fingerprint()`
returns `None`.
