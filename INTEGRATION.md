# Integrating holloman3 into YARA-X

The holloman3 crate provides the core fingerprinting engine. To expose it as a
YARA-X module accessible from YARA rules, four integration steps are needed:

## 1. Add the dependency

In your YARA-X fork's `lib/Cargo.toml`:

```toml
[dependencies]
holloman3 = { path = "tools/holloman3" }

[features]
holloman-module = []
default-modules = ["holloman-module"]
```

## 2. Define the protobuf schema

Create `lib/src/modules/protos/holloman.proto`:

```protobuf
syntax = "proto2";
import "yara.proto";
package holloman;

option (yara.module_options) = {
  name: "holloman"
  root_message: "holloman.Holloman"
  cargo_feature: "holloman-module"
};

message Holloman {
  optional string fingerprint = 1;
  optional string clusterid = 2;
  optional string version = 3;
  optional bool avx2 = 4;
  optional string error = 5;
  optional int32 order = 6;
  optional string order_char = 7;
}
```

The `yara.module_options` extension tells YARA-X's `build.rs` to auto-generate
the module declaration in `modules.rs`. No manual registration code is needed
in the build system.

## 3. Implement the module

Create `lib/src/modules/holloman/mod.rs`:

```rust
use std::sync::OnceLock;
use yara_x::modules::ModuleError;
use yara_x::mods::prelude::*;

// Include the generated protobuf code.
pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/protos/mod.rs"));
}
pub use proto::holloman::Holloman;

// AVX2 detected once at module init.
static AVX2: OnceLock<bool> = OnceLock::new();

fn holloman_main(data: &[u8], _meta: Option<&[u8]>) -> Result<Holloman, ModuleError> {
    let mut out = Holloman::new();
    out.version = Some("3.0.0".into());
    out.avx2 = Some(*AVX2.get_or_init(|| holloman3::is_avx2_available()));

    if !out.avx2() {
        out.error = Some("AVX2 required".into());
        return Ok(out);
    }

    // The holloman3 crate does all the work.
    out.fingerprint = holloman3::fingerprint_str(data);
    out.clusterid   = holloman3::cluster_id(data);

    if out.fingerprint.is_none() {
        out.error = Some(
            if data.len() < 1024 { "file too small (< 1 KB)".into() }
            else { "fingerprint failed".into() }
        );
    }
    Ok(out)
}

register_module!("holloman", Holloman, holloman_main);
```

**Key call sites** — the entire fingerprint pipeline is two function calls:

| holloman3 API | Returns | Used for |
|---|---|---|
| `fingerprint_str(data)` | `Option<String>` | `holloman.fingerprint` field |
| `cluster_id(data)` | `Option<String>` | `holloman.clusterid` field |
| `is_avx2_available()` | `bool` | `holloman.avx2` field |

## 4. Feature-gate and build

- `lib/Cargo.toml`: add `holloman-module = []` to features, include in `default-modules`
- `lib/src/modules/modules.rs`: the auto-generated file gets `#[cfg(feature = "holloman-module")] mod holloman;`
- The `build.rs` auto-discovers the `.proto` file via `globwalk("src/modules/protos/**")`

Build with:

```bash
cargo build --release -p yara-x-cli
```

The `yr` binary will include the holloman module automatically.

## Module Lifecycle

```
YARA rule: import "holloman"
  → Scanner calls holloman_main(data, meta) per file
    → holloman3::fingerprint_str(&data)
      → Hilbert order calculation (file size → order)
      → AVX2 d2xy batch (8 distances/SIMD iteration)
      → map_buffer_avx2 (zero-fill + Hilbert mapping)
      → lanczos::downsample (two-pass fixed-point Lanczos-3)
      → rotate_90_cw
      → format as "<order_char><32 hex chars>"
    → Returns Holloman protobuf
  → Rule engine evaluates: holloman.fingerprint == "..."
```

## Standalone Usage (Without YARA-X)

The holloman3 crate works standalone without YARA-X:

```rust
use holloman3;

let data = std::fs::read("suspicious.exe").unwrap();
if let Some(fp) = holloman3::fingerprint_str(&data) {
    println!("fingerprint: {}", fp);
}
if let Some(cid) = holloman3::cluster_id(&data) {
    println!("cluster-id: {}", cid);
}
```

This is useful for batch fingerprinting, database indexing, and tools that
don't need the full YARA rule engine.
