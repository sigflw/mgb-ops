# Chua acquisition and MGB Core integration

This increment replaces provider acquisition with a Chua library dependency and
replaces the regional numerical-engine adapter with MGB Core's committed river
extension protocol. It builds on the
[workspace data contract](workspace-data-and-model-contract.md) and its
[broader plan](../plans/workspace-data-and-model-contract.md). Supported behavior
belongs in the contracts; ownership belongs in the architecture; scientific
qualification belongs in references.

## Workspace increment

The [workspace split](../../docs/architecture.md) uses the committed river
protocol. The adapter distinguishes authentication failures from invalid data
and unavailable cycles. Only unavailability permits fallback.
The focused conversion test supplies classified stream errors. Live 401 and
403 responses and typed error propagation through scheduling remain unqualified.

All direct Terrio dependencies now use the published library. The
[spatial backend](../../crates/mgb-prepro/docs/spatial_backend.md) records
the enabled drivers. The [Jacuí capture](../../crates/mgb-prepro/tests/regression/jacui/README.md)
covers all five stages for BHAE, TDXHydro and HydroSHEDS.

The [raster class map](../../crates/mgb-prepro/docs/stage5_mini_sampling_cli.md#raster-class-map)
is shared by sampling, the desktop soil editor, soil creation and mapped
parameter validation. The example reproduced every byte of the 527-row
BHAE sample CSV. A separate regional check used the nine existing soil and
vegetation label pairs with synthetic codes. It rejected deliberate swaps in
each file and preserved the original 135-watershed soil file on re-export.
This checks BLC order and labels. It provides no evidence for the meaning of
a particular regional raster's codes.

Use a supplied class raster for the basin demo. HRU construction is deferred.
The capture uses cropped data. A complete basin run still needs source
acquisition, reviewed code assignments and parameters, simulation-file
generation and independent engine checks.

The Chua pin includes its flat collection layout and canonical provider
variable codes. MGB adapters translate those codes during transient intake and
register the decoded data directly in MGB's workspace. The shared Terrio
release supplies GRIB decoding in Chua and spatial I/O in MGB. The locked
Linux suites passed with the new dependency, including provider fixtures for
ANA, BNDMET, ONS, IMERG, ECMWF and NOAA. Linux and Windows dependency
graphs resolve one Terrio version.

The earlier engine evidence below remains scoped to its recorded fixture and
binary. RS-Hydro operational acceptance still requires an approved engine and
regional inputs, station and outlet rules, source freshness and outage policy,
historical issuance tests, restart or warm-up qualification and supervised
shadow cycles before distribution.

## Delivery status before the workspace split

The acquisition and engine implementations passed combined validation. The Chua
prerequisite is merged and the dependency is pinned to that committed source.
Formatting and all-target Clippy with warnings denied passed for both default and
desktop features. The full default suite passed 227 tests with eight explicitly
ignored checks; the desktop suite passed 302 with eleven explicitly ignored.
Neither suite had failures. The real Ops engine qualification also passed
separately. The
[engine qualification record](../../references/regression/river-engine.md)
owns source, binary and fixture identities and scientific limits.

Both Linux release binaries built. Release CLI version/help and fresh workspace
initialization passed. Actual release inspection confirmed native SQLite, codec
and crypto symbols and resolved dynamic dependencies, including the C++ runtime.
The [startup and platform limits](#qualification-and-capability-limits) remain
explicit.

The earlier workspace qualification remains evidence for its recorded source
and engine; it does not qualify these replacements.

## Integration boundaries

- Chua supplies provider transport, native parsing and reusable temporal
  operations. Ops registers immutable canonical inputs and owns downstream QC,
  operator corrections, selections and replay. Chua's mutable collection is not
  the authority for frozen run inputs.
- The Chua prerequisite exposes batches, transient source receipts, execution
  controls and precise partial outcomes without introducing a persistent
  provenance subsystem. Ops retains real source identities after downloads are
  removed and publishes coverage only with committed canonical data.
- The approved native-dependency scope is limited to the audited Chua closure.
  The repository rules own the exception and its limits. Owned Rust continues
  to forbid unsafe code.
- The engine target is committed
  `d0d82d91cd116ffc5e1d7a774e699aeb9e927ebe`. Uncommitted engine work is excluded.
  Regional adapter replacement is intentional: old engine definitions and
  incompatible input layouts fail explicitly, without conversion or fallback.
- Flow sites require explicit new configuration distinguishing local
  assimilation targets from downstream hydraulic conditions. Existing
  substitution mappings do not silently acquire a different scientific meaning.

## Completed acceptance

- ANA XML, BNDMET rain/wind, ONS, IMERG Early, ECMWF and NOAA acquisition and
  saved native-source imports use Chua. Provider-specific fixtures exercise time,
  unit, completeness, duplicate, missingness and paired-component behavior.
  Application publication checks cover retry/reuse, revised sources, partial
  failure and cancellation; these do not establish live-provider coverage.
- Typed per-file receipts and native forecast intervals survive disposable source
  removal. Independent source imports reuse matching local facts; frozen
  selections retain their original identities and native bytes during portable
  import, including into a workspace with an independently registered equivalent.
- Revised rainfall clears automatic flags only for changed samples. Unchanged
  samples retain their flags and frozen historical revisions retain both their
  earlier value and flags. Registration, review and subsequent QC recomputation
  passed. Interrupted publication and unsuccessful-request coverage checks passed.
- Incompatible registry structures are rejected on open. The integrated checks
  cover missing tables, renamed or extra columns and old level-edit constraints;
  this is structural validation, without schema versions or migration.
- The locked default and desktop dependency graphs, implementation sources and
  native build scripts were reviewed for Linux GNU and Windows MSVC. The Turso
  Aegis route selects its Rust implementation. Graph resolution does not establish
  linkage or runtime behavior; existing unrelated crypto deviations remain open
  under the [dependency rules](../../docs/contracts/rules-exceptions.md#rust-safety-and-dependency-policy).
- Modern inspection, nested input capture, scenario-specific preparation,
  complete-axis execution, decoding, retention and portable replay passed.
  The clean target binary qualifies all 8,649 catchments over six hours, exact
  independently decoded flow/raw-level/signed-HAND values, chart datum arithmetic,
  all four intermediate checkpoint payloads and replay after original-source
  removal. Synthetic rainfall and direct engine evidence remain distinguished
  from live acquisition and operational hydrological validation.
- Shared registry, forecast identity, configuration, recipe, forcing and
  documentation interactions have been reconciled. Checkpoint capture maps native
  labels once to qualified physical timestamps and preserves complete companions.

## Qualification and capability limits

Desktop startup was attempted with an isolated fresh workspace and settings. It
reached window initialization, then failed because no X11 or Wayland display was
available. This does not qualify graphics behavior. Windows and operator graphics
hardware remain unqualified; resolving their dependency graphs is not execution
evidence.

Restart consumption remains disabled until an application-driven continuous/split
comparison qualifies it. Initial checkpoint capture is rejected because the
committed engine overwrites that payload. Muskingum–Cunge execution is rejected
while the canonical result requires hydraulic levels, which that engine path does
not compute. A future flow-only capability needs its own contract and evidence.

Earlier regional engine definitions, old model layouts and prior substitution
mappings have no conversion or fallback. Fresh compatible registries, reviewed
modern model inputs and explicit hydraulic-site setup are required. Credentialed live
provider coverage, a complete NOAA forecast schedule, long regional runs and
numerical equivalence to the historical regional engine are not claimed.

The existing station-file follow-up and unrelated workspace review gaps retain
their status in the workspace implementation specification. New integration
evidence does not silently close them.
