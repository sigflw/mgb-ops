# MGB

MGB is a Rust library and command-line toolset for hydrography and model inputs.
Its first module, `mgb_prepro::prepro`, prepares vector networks, mini-basins, terrain
products, and model attributes using explicit segment and downstream IDs.

All five preprocessing stages are implemented in Rust, with library APIs, CLI
commands, and Jacui regression tools. The stage contracts define their scientific
behavior.

## Build and check

Run these commands from the workspace root. Preprocessing comes from
`sigflw/mgb-vechy` at `6a0a5e207c4ff0211eef2fbf8133a9f8406d010c`. See the
[preprocessing license](LICENSE). All geospatial I/O, coordinate transforms, geometry,
and compression use Rust implementations; no GDAL, GEOS, PROJ, SQLite, or
native codec development packages are required for the preprocessing library. The integrated CLI also
builds Chua and needs the [workspace build tools](../../README.md#development).

Vector inputs are FlatGeobuf and GeoPackage. Raster inputs are GeoTIFF/COG.
ESRI FileGDB is no longer supported.
The [spatial backend evaluation](docs/spatial_backend.md) records the selected
libraries, supported files, and validation rules.

```bash
cargo build --locked -p mgb-prepro
cargo run --locked --bin mgb -- --help
cargo run --locked --bin mgb -- prepro --help
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --all-targets --locked
```

The executable is `mgb`; scientific commands use `mgb prepro <stage>`.
The public library namespace is `mgb_prepro::prepro`. Within this crate,
each scientific stage has its own module (`roi`, `aggregation`, `preparation`,
`terrain`, and `sampling` under `mgb_prepro::prepro`).

## Frozen preprocessing workflow

| Stage | Capability | Main products |
| --- | --- | --- |
| 1. [Define ROI](docs/stage1_roi_cli.md) | Implemented: upstream outlet union and normalized hydrography. | ROI catchments and segments. |
| 2. [Aggregate mini-basins](docs/stage2_aggregation_cli.md) | Implemented: group source units using area, length, and network rules. | Mini catchments, reaches, and source-to-mini mapping. |
| 3. [Prepare raster data](docs/stage3_prepare_data.md) | Implemented: aligned inputs, raster ownership, and matching drainage. | Prepared DEM, optional rasters, and mini-ID grids. |
| 4. [Terrain products](docs/stage4_terrain_cli.md) | Implemented: confined routing, HAND, and terrain-to-drainage distance. | HAND, LTND, diagnostics, and optional directions. |
| 5. [Sample mini-basins](docs/stage5_mini_sampling_cli.md) | Implemented: terrain, HRU, and flooded-area summaries. | Mini attribute CSV and missing-data reports. |

Stage names remain `define-roi`, `aggregate`, `prepare`, `terrain-products`, and
`sample-minis`, under the `prepro` CLI namespace. The
[shared data contracts](docs/shared_data_contracts.md) freeze output schemas,
filenames, units, and audit stage identifiers.

## Scientific references

The [Jacui reference](tests/regression/jacui/README.md) covers BHAE, TDXHydro,
and HydroSHEDS.
Large captured assets stay local. Rust tools verify checksums, run an external
candidate, and compare decoded products; stage manifests record runtime and
product checksums:

```bash
cargo run --release --example jacui -- verify
cargo run --release --example jacui -- --help
```

[Synthetic terrain fixtures](tests/regression/synthetic/README.md) preserve
focused routing examples exercised against the Rust terrain kernels. The historical
reference source and tests remain available at commit
`0e29ede1d2fbb729cbdffebb2eb5b13bebf231c0`.

Sampling consumes an existing categorical raster and an optional
[ordered class map](docs/stage5_mini_sampling_cli.md#raster-class-map).
Constructing a new HRU raster is deferred. A complete simulation input directory
still requires model file generation and reviewed parameters.
