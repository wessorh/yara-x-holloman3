# hollomon3 Distribution

## Distribution Channels

The hollomon3 crate is distributed through three channels:

| Channel | URL | Purpose |
|---------|-----|---------|
| **cask.io** | `https://cask.io/crates/hollomon3` | Primary crate registry |
| **GitHub** | `https://github.com/wessorh/yara-x-hollomon3` | Source code and releases |
| **plan10.org** | `https://plan10.org/crates/hollomon3` | Download mirror |

## Directory Layout

```
dist/
├── hollomon3-3.0.0.cask              # the package (29.9 KB compressed)
├── hollomon3-3.0.0.cask.sha256       # SHA-256 checksum
├── cask.io/                           # cask.io web distribution
│   └── crates/
│       ├── index.html                 # all crates listing
│       └── hollomon3/
│           └── 3.0.0/
│               ├── index.html         # crate download page
│               ├── hollomon3-3.0.0.cask
│               └── hollomon3-3.0.0.cask.sha256
└── plan10.org/                        # plan10.org mirror
    └── crates/
        ├── index.html                 # all crates listing
        └── hollomon3/
            └── 3.0.0/
                ├── index.html         # crate download page
                ├── hollomon3-3.0.0.cask
                └── hollomon3-3.0.0.cask.sha256
```

## Deployment

### cask.io

Upload via the cask.io API or CLI:

```bash
cask publish dist/hollomon3-3.0.0.cask
```

Or upload the web distribution files to the cask.io web server:

```bash
rsync -avz dist/cask.io/ user@cask.io:/var/www/cask.io/
```

### plan10.org (mirror)

```bash
rsync -avz dist/plan10.org/ user@plan10.org:/var/www/plan10.org/
```

### nginx configuration

```nginx
location /crates/ {
    root /var/www/<domain>;
    types { application/gzip cask; }
    autoindex off;
}
```

## Verification After Deployment

```bash
# cask.io
curl -I https://cask.io/crates/hollomon3/3.0.0/hollomon3-3.0.0.cask
curl -s https://cask.io/crates/hollomon3/3.0.0/hollomon3-3.0.0.cask.sha256

# plan10.org mirror
curl -I https://plan10.org/crates/hollomon3/3.0.0/hollomon3-3.0.0.cask
curl -s https://plan10.org/crates/hollomon3/3.0.0/hollomon3-3.0.0.cask.sha256

# GitHub
curl -I https://github.com/wessorh/yara-x-hollomon3/releases/latest
```
