#!/usr/bin/env bash
# install.sh — add the holloman module to a YARA-X checkout
#
# Usage:
#   ./install.sh [--build] [PATH/TO/YARA-X]
#
#   --build    cargo build --release -p yara-x-cli after patching
#   PATH       path to yara-x clone (default: current directory)
#
# Prerequisites:
#   - Rust 1.80+, x86_64 CPU with AVX2
#   - A clone of https://github.com/VirusTotal/yara-x
#
# What this does:
#   1. Edits lib/Cargo.toml        (feature flag, default-modules, dependency)
#   2. Creates …/protos/holloman.proto
#   3. Creates …/holloman/mod.rs
#   4. Edits lib/src/modules/modules.rs
#   5. Edits lib/src/modules/protos/generated/mod.rs
#   6. Edits lib/src/modules/mod.rs
#
# License: Apache 2.0 — Copyright (c) 2020-2026 Support Intelligence, Inc.

set -euo pipefail

BUILD=false
YARAX_DIR=""

for arg in "$@"; do
    case "$arg" in
        --build) BUILD=true ;;
        -h|--help)
            sed -n '2,18p' "$0"
            exit 0
            ;;
        *) YARAX_DIR="$arg" ;;
    esac
done

YARAX_DIR="${YARAX_DIR:-.}"

# ---------------------------------------------------------------------------
# sanity checks
# ---------------------------------------------------------------------------
if [ ! -f "$YARAX_DIR/lib/Cargo.toml" ]; then
    echo "ERROR: $YARAX_DIR/lib/Cargo.toml not found — is this a yara-x checkout?"
    exit 1
fi

LIB="$YARAX_DIR/lib"
MODULES="$LIB/src/modules"
PROTOS="$MODULES/protos"
GENERATED="$PROTOS/generated"
HOLLOMAN_DIR="$MODULES/holloman"

echo "==> Patching yara-x at $YARAX_DIR"

# ---------------------------------------------------------------------------
# helper: insert line after first match of a pattern
# ---------------------------------------------------------------------------
insert_after() {
    local pattern="$1" line="$2" file="$3"
    if grep -qF "$line" "$file" 2>/dev/null; then
        echo "    (already present)  $file"
        return 0
    fi
    if grep -qF -- "$pattern" "$file"; then
        sed -i "/$pattern/a\\$line" "$file"
        echo "    patched  $file"
    else
        echo "    SKIP: pattern not found: $pattern  ($file)"
    fi
}

# ---------------------------------------------------------------------------
# 1. lib/Cargo.toml
# ---------------------------------------------------------------------------
CARGOTOML="$LIB/Cargo.toml"
echo "── 1. $CARGOTOML"

# 1a — feature flag after vt-module block
FEATURE_BLOCK='# The `holloman` module generates 16-byte fingerprints via Hilbert curve
# mapping and Lanczos-3 downsampling for file identification and clustering.
holloman-module = ["dep:holloman3"]'

if grep -qF 'holloman-module' "$CARGOTOML" 2>/dev/null; then
    echo "    (already present)  feature flag"
else
    # find the line after the closing ] of vt-module and insert before # Enables all
    sed -i '/^# Enables all the default modules\./i\
# The `holloman` module generates 16-byte fingerprints via Hilbert curve\
# mapping and Lanczos-3 downsampling for file identification and clustering.\
holloman-module = ["dep:holloman3"]\
' "$CARGOTOML"
    echo "    patched  feature flag + block"
fi

# 1b — add to default-modules list
if grep -qF '"holloman-module",' "$CARGOTOML" 2>/dev/null; then
    echo "    (already present)  default-modules"
else
    sed -i '/^default-modules = \[/,/\]/{
        /"vt-module",/a\
    "holloman-module",
    }' "$CARGOTOML"
    echo "    patched  default-modules"
fi

# 1c — add dependency
if grep -qE '^holloman3\s*=' "$CARGOTOML" 2>/dev/null; then
    echo "    (already present)  dependency"
else
    sed -i '/^\[dependencies\]/a\holloman3 = { version = "3.0.0", optional = true }' "$CARGOTOML"
    echo "    patched  dependency"
fi

# ---------------------------------------------------------------------------
# 2. proto file
# ---------------------------------------------------------------------------
PROTOFILE="$PROTOS/holloman.proto"
echo "── 2. $PROTOFILE"

if [ -f "$PROTOFILE" ]; then
    echo "    (already present)  proto"
else
    cat > "$PROTOFILE" << 'PROTOEOF'
syntax = "proto2";
import "yara.proto";

package holloman;

option (yara.module_options) = {
  name : "holloman"
  root_message: "holloman.Holloman"
  cargo_feature: "holloman-module"
};

message Holloman {
  optional string fingerprint = 1;
  optional string clusterid   = 2;
  optional string version     = 3;
  optional bool   avx2        = 4;
  optional string error       = 5;
  optional int32  order       = 6;
  optional string order_char  = 7;
}
PROTOEOF
    echo "    created"
fi

# ---------------------------------------------------------------------------
# 3. module implementation
# ---------------------------------------------------------------------------
MODFILE="$HOLLOMAN_DIR/mod.rs"
echo "── 3. $MODFILE"

if [ -f "$MODFILE" ]; then
    echo "    (already present)  module"
else
    mkdir -p "$HOLLOMAN_DIR"
    cat > "$MODFILE" << 'RUSTEOF'
use crate::mods::prelude::*;
use crate::modules::protos::holloman::*;

const ORDER_ALPHABET: &str = "  cdefghijkmnopqrstuvwxyz";

fn holloman_main(data: &[u8], _meta: Option<&[u8]>) -> Result<Holloman, ModuleError> {
    let mut out = Holloman::new();
    out.version = Some("3.0.0".into());
    out.avx2 = Some(holloman3::is_avx2_available());

    if !out.avx2() {
        out.error = Some("AVX2 required".into());
        return Ok(out);
    }

    out.fingerprint = holloman3::fingerprint_str(data);
    out.clusterid   = holloman3::cluster_id(data);

    // Extract order from fingerprint string's first character
    if let Some(ref fp) = out.fingerprint {
        let order_char = fp.chars().next().unwrap_or(' ');
        out.order_char = Some(order_char.to_string());
        if let Some(pos) = ORDER_ALPHABET.find(order_char) {
            out.order = Some(pos as i32);
        }
    }

    if out.fingerprint.is_none() {
        out.error = Some(
            if data.len() < 1024 {
                format!("file too small ({} bytes, minimum 1,024)", data.len())
            } else {
                "fingerprint failed".into()
            }
        );
    }
    Ok(out)
}

register_module!("holloman", Holloman, holloman_main);
RUSTEOF
    echo "    created"
fi

# ---------------------------------------------------------------------------
# 4. modules.rs
# ---------------------------------------------------------------------------
MODULESRS="$MODULES/modules.rs"
echo "── 4. $MODULESRS"

if grep -qF 'holloman-module' "$MODULESRS" 2>/dev/null; then
    echo "    (already present)  modules.rs"
else
    sed -i '/^#\[cfg(feature = "hash-module")\]$/{
n
/^mod hash;$/a\
#[cfg(feature = "holloman-module")]\
mod holloman;
}' "$MODULESRS"
    echo "    patched"
fi

# ---------------------------------------------------------------------------
# 5. generated/mod.rs
# ---------------------------------------------------------------------------
GENMOD="$GENERATED/mod.rs"
echo "── 5. $GENMOD"

if grep -qF 'pub mod holloman;' "$GENMOD" 2>/dev/null; then
    echo "    (already present)  generated/mod.rs"
else
    sed -i '/^pub mod hash;$/a\pub mod holloman;' "$GENMOD"
    echo "    patched"
fi

# ---------------------------------------------------------------------------
# 6. mod.rs — public exports
# ---------------------------------------------------------------------------
MODRS="$MODULES/mod.rs"
echo "── 6. $MODRS"

if grep -qF 'pub use super::protos::holloman;' "$MODRS" 2>/dev/null; then
    echo "    (already present)  mod.rs exports"
else
    sed -i '/^    \/\/\/ Data structure returned by the `elf` module\.$/{
n
/^    pub use super::protos::elf::ELF;$/a\
    \/\/\/ Data structures defined by the `holloman` module.\
    \/\/\/\
    \/\/\/ The main structure produced by the module is [`holloman::Holloman`].\
    \/\/\/\
    pub use super::protos::holloman;\
    \/\/\/ Data structure returned by the `holloman` module.\
    pub use super::protos::holloman::Holloman;
}' "$MODRS"
    echo "    patched"
fi

# ---------------------------------------------------------------------------
# verify
# ---------------------------------------------------------------------------
echo ""
echo "==> Patch complete. Files touched:"
echo "    EDIT   $CARGOTOML"
echo "    CREATE $PROTOFILE"
echo "    CREATE $MODFILE"
echo "    EDIT   $MODULESRS"
echo "    EDIT   $GENMOD"
echo "    EDIT   $MODRS"

# ---------------------------------------------------------------------------
# optional build
# ---------------------------------------------------------------------------
if $BUILD; then
    echo ""
    echo "==> Building yara-x-cli …"
    cd "$YARAX_DIR"
    cargo build --release -p yara-x-cli
    echo ""
    echo "==> Build succeeded.  Test with:"
    echo "    echo 'import \"holloman\"' > test.yar"
    echo "    echo 'rule t { condition: holloman.fingerprint != \"\" }' >> test.yar"
    echo "    ./target/release/yr scan test.yar /path/to/samples/"
else
    echo ""
    echo "    Run with --build to compile, or:"
    echo "    cd $YARAX_DIR && cargo build --release -p yara-x-cli"
fi
