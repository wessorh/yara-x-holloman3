# Integrating hollomon3 into YARA-X

The hollomon3 crate provides the core fingerprinting engine. To expose it as a
YARA-X module accessible from YARA rules, four integration steps are needed:

## 1. Add the dependency

In your YARA-X fork's `lib/Cargo.toml`:

```toml
[dependencies]
hollomon3 = { path = "tools/hollomon3" }

[features]
hollomon-module = []
default-modules = ["hollomon-module"]
```

## 2. Define the protobuf schema

Create `lib/src/modules/protos/hollomon.proto`:

```protobuf
syntax = "proto2";
import "yara.proto";
package hollomon;

option (yara.module_options) = {
  name: "hollomon"
  root_message: "hollomon.Hollomon"
  cargo_feature: "hollomon-module"
};

message Hollomon {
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

Create `lib/src/modules/hollomon/mod.rs`:

```rust
use std::sync::OnceLock;
use yara_x::modules::ModuleError;
use yara_x::mods::prelude::*;

// Include the generated protobuf code.
pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/protos/mod.rs"));
}
pub use proto::hollomon::Hollomon;

// AVX2 detected once at module init.
static AVX2: OnceLock<bool> = OnceLock::new();

fn hollomon_main(data: &[u8], _meta: Option<&[u8]>) -> Result<Hollomon, ModuleError> {
    let mut out = Hollomon::new();
    out.version = Some("3.0.0".into());
    out.avx2 = Some(*AVX2.get_or_init(|| hollomon3::is_avx2_available()));

    if !out.avx2() {
        out.error = Some("AVX2 required".into());
        return Ok(out);
    }

    // The hollomon3 crate does all the work.
    out.fingerprint = hollomon3::fingerprint_str(data);
    out.clusterid   = hollomon3::cluster_id(data);

    if out.fingerprint.is_none() {
        out.error = Some(
            if data.len() < 1024 { "file too small (< 1 KB)".into() }
            else { "fingerprint failed".into() }
        );
    }
    Ok(out)
}

register_module!("hollomon", Hollomon, hollomon_main);
```

**Key call sites** — the entire fingerprint pipeline is two function calls:

| hollomon3 API | Returns | Used for |
|---|---|---|
| `fingerprint_str(data)` | `Option<String>` | `hollomon.fingerprint` field |
| `cluster_id(data)` | `Option<String>` | `hollomon.clusterid` field |
| `is_avx2_available()` | `bool` | `hollomon.avx2` field |

## 4. Feature-gate and build

- `lib/Cargo.toml`: add `hollomon-module = []` to features, include in `default-modules`
- `lib/src/modules/modules.rs`: the auto-generated file gets `#[cfg(feature = "hollomon-module")] mod hollomon;`
- The `build.rs` auto-discovers the `.proto` file via `globwalk("src/modules/protos/**")`

Build with:

```bash
cargo build --release -p yara-x-cli
```

The `yr` binary will include the hollomon module automatically.

## Module Lifecycle

```
YARA rule: import "hollomon"
  → Scanner calls hollomon_main(data, meta) per file
    → hollomon3::fingerprint_str(&data)
      → Hilbert order calculation (file size → order)
      → AVX2 d2xy batch (8 distances/SIMD iteration)
      → map_buffer_avx2 (zero-fill + Hilbert mapping)
      → lanczos::downsample (two-pass fixed-point Lanczos-3)
      → rotate_90_cw
      → format as "<order_char><32 hex chars>"
    → Returns Hollomon protobuf
  → Rule engine evaluates: hollomon.fingerprint == "..."
```

## Standalone Usage (Without YARA-X)

The hollomon3 crate works standalone without YARA-X:

```rust
use hollomon3;

let data = std::fs::read("suspicious.exe").unwrap();
if let Some(fp) = hollomon3::fingerprint_str(&data) {
    println!("fingerprint: {}", fp);
}
if let Some(cid) = hollomon3::cluster_id(&data) {
    println!("cluster-id: {}", cid);
}
```

This is useful for batch fingerprinting, database indexing, and tools that
don't need the full YARA rule engine.
