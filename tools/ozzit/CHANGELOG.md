# Unreleased

- Every command that reads a workbook, `audit` included, now refuses one whose parts declare more than 1 GiB of unpacked data in total. A small file could use several GB of memory.
- `audit` no longer opens a link target on another computer, such as `\\server\share\Book.xlsx`. It reports 'a network file not checked'. On Windows, looking for the file signs in to the server the workbook names, and an unreachable one held the audit for about 45 seconds.
- `audit` no longer stops with a panic on a cell address past the sheet's edge, and refuses a formula longer than Excel allows. A link target holding `%+` before a digit is read as written.
- `verify_cache` and `refresh_cache` refuse a second workbook instead of ignoring it. An argument that is not valid Unicode is a usage error, not a panic. `ozzit -h` and `ozzit audit --help` print their usage.
- Relicensed Ryan Duguid's original work under Apache-2.0. Earlier releases keep their original terms.
- `workbook_palette` retires ivory `#FFFFF0`. Text on dark fills becomes platinum `#E5E4E2`, and so do blue-text input fills, matching the other inputs. Grounds and bands become white: ivory fills, help-block fills and the theme's `lt2` slot. The cash-flow legend reads 'Blue text / platinum fill'. The practice calculator builders draw header text in platinum and `lt2` in white.

# Ozzit tooling changes

## 4.0.0 (in progress, unpublished)

`verify_cache` now refuses a shared-string index that is not plain digits naming
an entry. It read `-1` as the last string, as Python's list indexing does, and
accepted `+0`, ` 0` and `1_0`; an index past the table now names the index and
the table's size instead of 'list index out of range'.

`verify_cache` also refuses a dump row whose position is not plain digits, such
as `+1`, ` 1`, `1_0` or `١`, all of which Python's `int()` read. `verify_cover`
and `workbook_palette` read only ASCII digits as a shared-string or font index,
and `workbook_palette` names a font index past the fonts instead of 'list index
out of range'.

The function count gate now fails a row in the function guide's module table that names a module
`functions.csv` does not list. It skipped one, although its comment said such a row fails.

`verify_sources` now fails a LET binding nothing reads, not only an unread date
conversion. A `_` prefix marks one left unread on purpose. The 3 that main
already holds are listed in `KNOWN_UNREAD`, because removing them changes the
defined names; the gate fails when one is cleared and its entry stays. Native
tests now hold every function's help to having a worked example, and the
callees in `docs/workbook-use.md` to the calls in `src/`.

`verify_signatures` stopped reading a help's examples at a `Formula:` row, so it
never checked the examples of `Corkscrewλ`, `CorkScrewReversalλ` and
`Depreciateλ`. It now reads all 147 example blocks, up from 144.

New gate `verify_counts`: the README, `AGENTS.md`, `llms.txt`, 4 guides and the
4 banner titles stated the function count by hand, and some still said 143 after
v3.6.0 shipped 150. The gate keeps a register of each statement of the function,
help-table and module-name counts, anchored on its wording, and of what it
describes: `main`, the newest release tag, or the release it names. It compares
each with `functions.csv` in the working tree or at that tag, and fails, naming
file and line, when one disagrees or can no longer be found. True statements
about older releases pass; a release candidate may still present the release
before it; a statement naming an untagged release other than the changelog's
newest cut fails. Where `GITHUB_REPOSITORY` is `ryanduguid/Ozzit`, as in its own CI, it
also reads the About description through `gh api`. Locally and in a fork it
reports what it skipped; in GitHub Actions, missing release tags, a missing token
or an unreadable About description fail it.
CI runs it after `verify_cover`. It also sweeps tracked prose, text and images
for a function or name count the library has had, or any help-table count,
outside the register, so a new place that states the size must be registered or
listed in `EXEMPT`. `ozzit sync_counts` rewrites the statements about `main` and
the newest release after a release is tagged; statements naming a release, the
About description and the drawn banners and social card stay with the
maintainer. The social card is registered, now that it states the current count.
The function guide's count of the names without a worksheet of their own, and its
split into LAMBDA functions and About tables, is registered too: it compares
with the names in `functions.csv` that no sheet in `ozzit.xlsx` is named for.

`audit` reviews any workbook without writing to it. It compares formulas in relative
R1C1 form, whole columns and rows included, a shared formula's dependants taking their anchor's pattern, and lists a
plain number between 2 formula cells of one pattern in a row or column; an external
link whose local file does not exist, that Excel marked missing or that is remote;
and hidden or very hidden sheets and hidden defined names. String literals, quoted
sheet names, function names such as `LOG10` and references past `XFD1048576` are not
read as references. It exits 1 when it finds any.
A Mac volume-colon target such as `Macintosh HD:Users:a.xlsx` is checked at
`/Volumes/Macintosh HD/Users/a.xlsx` and on the startup disk at `/Users/a.xlsx`, not
as a path relative to the workbook, and is reported as not found on this computer
when neither exists.

`audit` also follows the references the file records. It lists a defined name
for a range or constant that no formula, rule, chart or other part uses
(built-in and hidden names, and names holding a formula that calls a function,
are left out); a row whose label contains the word 'check' and whose
formulas no formula outside the row reads and which read no other check, so no
summary shows them; a number or formula between a `SUM` of one range in the
total's own column or row and that total, which the total leaves out and no
formula outside its row reads; each group of formula cells that read one another,
the arguments of `ROW`, `COLUMN`, `ROWS`, `COLUMNS`, `ISREF`, `ISFORMULA`,
`FORMULATEXT` (including `_xlfn.`) and `CELL`'s position forms aside; and
iterative calculation being on. A workbook whose cells use `INDIRECT` or `OFFSET`
is not checked for buried checks or unlinked rows, and says so.

`native_checks` writes `docs/native-checks.csv`: for each name in
`functions.csv`, the generated help and worked-example assertions, the
hand-written self-test calls and the worksheet formula cells that reach it, read
from tracked files without Excel. A native test fails when the record is stale.
Names the self-test builds at run time, such as the 4 rolling functions, are not
counted, so the record can understate a function's checks.

Port the documentation, template and repository tests to `tests/repository/`,
one module per former Python file: 134 original test methods become 164 native
tests and an ignored one that rewrites the cross-check cases. The cargo test and
coverage jobs now set `VERSION_BASE`. The pyxirr comparison and the 2 Windows
PowerShell filter tests stay in Python. Production code is unchanged.

Port the release-attestation and citation checks to
`tests/repository/repository_policy.rs`, which parses YAML 1.2 with `saphyr` as a
test-only dependency and fails on a mapping key that is tagged, a `<<` merge key
or not a string. `mypy.ini`'s `disallow_untyped_defs` replaces the Python
signature check, and the `requirements-citation` files are removed.

Retire the 7 Python gate references (`verify_workbook`, `verify_sources`,
`verify_signatures`, `verify_previous_names`, `verify_index`, `verify_cover` and
`verify_afe`), their 115 Python test methods, whose contracts already run as
native tests, and `ozzit compare_gates`, which needed them. The 9 native CI
gates are unchanged. Unrelated methods in mixed test files stay; the pyxirr
comparison and QuantLib generator stay in Python.

Retire the Python release-bundle tool and its 44 tests, whose contracts already
run natively. Provenance moves to schema 2, which names each of the 7 static
gates by its native command; the verifier accepts only schema 2, and schema 1
bundles verify from their own tags. The recorded Python replay keeps all 91
verdicts through a schema 2 test adapter. The attest workflow builds the native
verifier in a read-only job and runs it in the privileged job after a SHA-256
check, so compilation never holds write or OIDC permissions. The 7 Python gate
references and the comparator remain for now.

Retire the Python help-spill and retained-evidence references and their exclusive
tests after mapping all 26 original methods to existing native checks. Keep all
9 ordinary native CI gates. The comparator explicitly excludes only these 2
retired references and still fails for missing required or unclassified
references. All 7 schema 1 release gates, provenance and privileged workflow
remain unchanged.

Move gate comparison orchestration to `ozzit compare_gates PYTHON`, with the
existing Python gate references and an explicit interpreter. Preserve discovery,
POSIX argument splitting, status/channel comparison, ordered broken-input
mutations and owned temporary copies. Transfer the 3 original comparison tests,
add process and refusal checks and retire the old orchestrator/tests. The
ordinary CI caller and agent verification command use the native comparator.

Retire the Python CI aggregate-gate helper and its 39 transferred tests.
Both ordinary aggregate jobs now build the pinned native crate and invoke
`ozzit check_gates` with the existing arguments and result expression. Full
fetch-depth 2 checkouts retain compile-time inputs and the first parent; the
20-minute job limit allows cold builds. Required context names, needs,
conditions, permissions and the codecov exemption remain unchanged. Native
tests protect these contracts and execute the actual workflow invocations
on owned copies. Privileged attestation and release provenance are unchanged.

Add `ozzit check_gates` with the existing CI helper's job grammar, result and
needs checks, directory-entry resolution and first-parent removal checks.
All 39 baseline assertion sets transfer; owned physical commands add real Git
same-path, renamed, new, ambiguous and failed-parent cases. Explicit refusals
retain status and channels. Exceptions become controlled stderr; Git streams
use strict UTF-8 and universal newlines, retaining no timeout. Legacy locale
decoding remains an explicit compatibility gap. The Python reference and its
tests retired after qualification; both ordinary callers now use the native command.

Rust release static tests and the unchanged corpus retain applicable assertions
from the remaining 18 original methods, including all 22 provenance mutations.
New cases use the missing original Boolean, file, manifest, checksum and parser
inputs. The Python subprocess AST assertion remains with its reference; native
invocation checks retain separate argument vectors. Production code is unchanged.

Rust command tests retain the 6 original release execution contracts, with
real owned staging and independent semantic verification. They check HEAD
defaults, requested claims, refusal before staging, exact logical output and
input preservation. Private forwarding callbacks retain production root
discovery, checks, validation order and command error conversion.

Rust Git tests retain all 6 original checkout-binding contracts, including
the shipped workbook's manifest and full Git history, ordered read-only
queries, mismatched claims, dirty checkout and bad HEAD refusals, checked
invocation and failed queries. Private callbacks preserve the real public
queries, argument vectors, cwd, deadlines and operation order.

Rust semantic execution tests retain the 4 original independent-rerun,
path-spelling and failed-gate contracts. They check ordered arguments,
normalised evidence, first-failure stopping and exact diagnostics. Private
callbacks preserve the original public checks, executable, cwd and deadlines.

Rust release staging tests retain all 10 original staging contracts: exact
3-asset output, checksums, repeatability, refusal, cleanup and destination-race
preservation. A private seam injects the original mocked checks whilst the
public command retains its real checks, schema, labels and operation order.
All Python methods, callers and existing recorded cases remain.

Native-evidence tests retain applicable assertions from 13 Python contracts.
The unchanged replay covers all 43 original validation calls. New tests add
the original installed-workbook success fixture, refused-file preservation and
physical default/mismatched-release status and output, using owned trees.
Production code, Python helpers/callers and retained evidence remain unchanged.

Native help-spills tests retain applicable assertions from 14 Python contracts.
Existing corpus cases cover the help model, all 6 attribute permutations,
missing caches and row/column errors. Physical checks retain stale/current
status and output channels, refusal cases, UTF-8 defaults and unchanged inputs.
Exact trim and private column-index checks leave production code unchanged.
Every Python helper, caller and fresh import assertion remains.

Native workbook tests retain applicable assertions from 15 Python contracts,
including the exact 14-defect multiset, store failures, malformed parts, add-in
and forbidden-part matrices, scoped names, long names and physical commands.
Existing corpus records remain bound. Production code, Python helpers/callers
and fresh import assertions remain unchanged.

Native signature tests retain the applicable assertions from 17 Python contracts,
including all 5 ordered help mismatches, the normal floor refusal, published
help defects, unreadable sources and physical command defaults. Exact corpus
and foundation cases remain. A private fixture floor preserves the public
floor of 100. All Python helpers, callers and fresh import assertions remain.

Native source tests retain the applicable assertions from 36 Python contracts,
including exact defect ordering, modified known lists, parser edges, canonical
pairs, input failures and command defaults. Exact frozen corpus records remain
the coverage for existing cases. A private known-list parameter permits the
original fixtures; the public command retains its values, algorithm and output.
Python-only import tests and all Python helpers/callers remain unchanged.

Native index tests retain all applicable assertions from 18 Python contracts,
including the full header/CSV matrices, contradictory-first duplicates, missing
names, truncated rows, metadata mismatches, unreadable sources and command
defaults/refusals. Owned fixtures preserve files and directory entries. The
Python-only import assertion, production code and all Python callers remain.

Native AFE tests now retain all 20 Python gate contracts. They include all 6
stale module versions, missing Debt and non-Debt names, stale-first duplicates,
malformed stores, unreadable inputs, exact command defaults and both supported
output encodings. Fixtures use owned copies and preserve every input. Production
code, Python tests and live callers remain unchanged.

Native cover tests now retain all 15 Python gate contracts, including exact
reference failures, CSV matrices, stale labels and dates, decoy shared strings,
small-workbook success, input preservation and physical command defaults.
Production code is unchanged. The Python gate and live callers remain pending
comparison and release compatibility work.

Native previous-name tests now cover all 13 remaining Python test contracts:
ordered defect reports, CSV header precedence, ignored columns, truncated rows,
input failures, defaults and surplus arguments. A private test floor permits
small diagnostic fixtures; the public floor stays at 100. The Python gate and
its callers remain until comparison and release contracts can be retired.

The remaining Python `sanitise_workbook` helper module is retired. Its 13
writer, permission and raw-text contracts map to native tests, including real
partial-write errors, panic unwinding, regular-file replacement refusal,
overlapping stages, exact UTF-8/newlines and the original level-9 workbook bytes.
The native open-stage lifetime differs from Python's closed stage; Python's
buffered-close error seam is explicitly retired, and panic tests do not prove
cleanup on process termination. Windows and Linux qualify their actual
permission branches. The exact live column helper moves to `verify_help_spills`
with its test; all 34 unrelated methods remain. Review regression fixtures now
use a standard-library ZIP builder. Archive algorithms and public APIs are unchanged.

The Python `verify_cache` tool and its exclusive `opc` helper are retired.
Rust retains their 26 test contracts, including typed Excel errors, OPC targets,
exact cell representations, missing/stale/floor precedence and 15,000-cell
nonfinite/tolerance cases. Private test seams retain the real temporary-dump
lifecycle and process arguments with fake runners. Physical command refusals
preserve status, stdout and stderr. All 26 unrelated mixed-file methods remain;
the shared column test follows its live helper. Active cache hints name
`ozzit verify_cache`. Native evidence and the PowerShell drivers are unchanged.

The Python `compile_sources` reference module is retired. Rust retains all
31 remaining compiler test contracts, including exact rendering and refusals,
unchanged index text and inline idempotency. The exact shared argument parser
now belongs to `verify_sources`, with its original test retargeted and an added
literal/array comma case. All 10 unrelated comparison tests remain. The deleted
Python module's import lifecycle test is explicitly retired.

The Python `compile_sources` command entry point is retired. Rust retains its
5 former command test contracts, including exact output, no-write checks and
workbook/index updates followed by a repeat run. Default paths, interleaved flags
and last-index selection are also checked. The shared Python compiler and all
43 unrelated tests remain.

The Python `sanitise_workbook` pass and command are retired. Rust retains all
14 former test contracts, including complete part restoration, ZIP metadata,
long literals, session and printer residue, exact command output and repeat-run
bytes. The 33-case replay, 7 shared Python helpers and 18 unrelated tests remain.

`polish_workbook.py` is retired. Rust retains its 13 former test contracts,
including exact presentation edits, guard diagnostics, absolute and relative
sheet targets and dedicated and inline idempotency checks. The frozen 31-case
replay is unchanged. The 7 unrelated mixed-file Python tests remain.

`sync_afe_store.py` is retired. Rust retains its 6 former test contracts,
including grouped names, inline idempotency, exact status/refusals and both
output encodings. Updated owned copies restore the complete decoded AFE store
and preserve every unrelated archive part. Shared Python AFE helpers remain.

`refresh_cache.py` is retired. Rust preserves its 8 former test contracts,
including the exact PowerShell arguments, 600-second deadline, failure output
and shared sanitiser call. Active diagnostics name `ozzit refresh_cache`; the
frozen cache corpus stays unchanged with an explicit hint adaptation in replay.

`aasb16_leases.py` and the final Python workbook helper are retired. Rust
retains all 20 writer, 7 shared-helper and final idempotency test contracts,
including exact parser output, source guards, index validation and raw CRLF
rollback. Formulas and independent arithmetic checks are unchanged.

`ato_benchmarks_rate_lookup.py` and its 4 unused shared workbook helpers are
retired, along with the unused Python compiler index-update wrapper. Rust retains
the apply, required-index, insertion, refusal, source-guard
and two-module recovery assertions. Formulas and independent arithmetic checks
are unchanged.

`rate_date_helpers.py` is retired. Its assertions now run in Rust, including
Financial/Dates write order, two-module recovery, optional-index notes, source
guards, final newlines and exact command output. Formula blocks and independent
day-count checks are unchanged.

`working_capital_days.py` is retired. Its apply, partial-state, missing-input,
source-guard and command-line assertions now run in Rust. Private failure hooks
verify source, compile and final workbook failures restore every original store.
Source blocks, arithmetic and the separate AFE sync step are unchanged.

`workbook_palette.py` is retired. Its component, workbook, template, refusal and
command-line assertions now run in Rust, including exact change counts, warning
colours, shared fonts, rich text, indexed backgrounds and byte no-ops.

`help_corrections.py` is retired. Its workbook/source, worksheet, shared-string,
refusal, command-line, temporary-sibling and AFE-order assertions now run in Rust.
A private staging callback exercises a partial source-stage failure and verifies
unchanged destination bytes and cleanup before any replacement.

`remove_residue.py` is retired. Its residue-removal, style-renumbering, freeze-pane,
refusal and command-line assertions now run in Rust, including complete restored
workbook parts, absolute sheet targets and preservation of other binary content types.

`help_links.py` is retired. Its apply, validation and command-line assertions now
run in Rust. Private source-write callbacks exercise both rollback paths and
verify that original workbook ZIP bytes are restored before the source restore.

`fy27_help_text.py` and `gst_help_text.py` are retired. Their character-length,
anchor-count, description, note-formatting and command-line assertions now run
in Rust. The GST sequence still requires an explicit AFE sync after text changes.

`cover_label.py`, `sheet_names.py` and `strip_revision_history.py` are retired.
Their rename, validation, command-line and rollback assertions now run in Rust.
The revision-strip transaction accepts private I/O callbacks so tests can fail
between writes and verify restoration of every source and the original ZIP bytes.

`generate_selftest_examples.py` and the Python fuzz reference are retired.
Their parser, exact decimal, fragment and command-line assertions now run in
Rust. The native fuzz harness also has a refusal control for zero tolerance.
The generated PowerShell fragment retains its bytes and historical header.

`build_module.py` is retired. Its assertions now run against the Rust module
builder, including command-line failures and unchanged destinations. The stale
output diagnostic points to `ozzit build_module`. The generated banner keeps
its historical Python filename so that the published `oz.txt` stays byte
identical.

The active parser fuzzing workflow now exercises the Rust implementations with
libFuzzer. Stable Rust tests replay the shared target and seed corpus. The
former Python harness has been retired after its assertions moved to Rust.

The Rust port is implemented alongside the base Python tools, which remain the
reference implementation: CI runs the gates through this binary and fails when
one disagrees with its Python twin. No workbook, source formula, cached result
or release evidence changes as part of the tooling port.

Dependency qualification: Rust flate2 1.1.10 with zlib-rs 0.6.8 reproduces all
169 deflated members of the base workbook byte for byte on Windows. The writer
also reproduces Python zipfile's sorted directory, fixed date and attributes.
ZIP reading is local: the end record, central directory and members are read
as Python's zipfile reads them. JSON, CSV, formula and HTML compatibility use
local helpers. Thirty-two commands are implemented; see README.md for their
scope and remaining encoding limits. `function_reference` is new, with no Python
twin: it reads each definition's help block into signature, description,
parameters, notes and worked examples, checks every name against the CSV index
and writes one JSON file, so a website or an agent can document every function
from the released source. Unused inherited dependencies were removed
from this checkpoint; later commands will add dependencies only when needed.
The optional pyxirr comparator's fixed-case reference outputs must be pinned
before replacing that runner.
QuantLib is used only by the optional fixture generator, not workbook tooling.
Excel remains the formula engine, driven by the existing PowerShell scripts.

### Deliberate compatibility differences

- XML and corrupt deflate diagnostics name the native parser's reason.
  Rejection, exit codes and unchanged destinations remain required.
- A previously uncaught Python exception becomes one error line and exit 1.
- Command dispatch becomes `ozzit <script_stem>`; normal arguments retain
  their spelling. Usage text will identify the native command.
- Undefined-reference tokens use deterministic order instead of Python's
  hash-set iteration order.
- Compressed ZIP bytes retain the frozen workbook's zlib-ng baseline. Stock
  zlib can encode identical parts and ZIP metadata with different deflate bytes.
- The retained-evidence JSON reader refuses a lone surrogate escape such as
  `"\ud800"`, even in a member the verifier ignores; Python keeps the value.
  The refusal fails closed and no retained record contains one.
- On Windows, source discovery reads only `src/*.txt` with a lowercase
  extension; Python's case-insensitive glob would also read `*.TXT`. The
  repository's modules all use the lowercase extension.
- The archive reader decompresses stored and deflated members only; Python's
  zipfile also reads bzip2, LZMA and Zstandard members. The writer emits
  classic ZIP records only: where Python would switch to ZIP64 (more than
  65,535 members, a member whose size times 1.05 exceeds 2,147,483,647 bytes,
  or a size, offset or directory field above that) it refuses instead. Both
  refusals happen before replacement and leave the destination unchanged. The
  committed workbook and recorded Excel saves use neither feature.
- The archive reader refuses a member whose stored or inflated data is
  shorter than its recorded uncompressed size, and a deflate stream that stops
  without its final block by the time it has yielded that many bytes (an empty
  stream included), even when the CRC matches. zipfile accepts these when all
  the recorded compressed bytes are present. Both refuse a required
  compressed-data read that returns no bytes and a CRC mismatch, and both
  ignore bytes after the first completed deflate stream. The native reader
  inflates the rest of that stream and refuses any decoding error in it;
  zipfile inflates at most 2,147,483,647 bytes per read and stops once it has
  the recorded size, so only the native reader refuses corruption beyond that
  much output. In an archive with another fault, this refusal can be the one
  reported. Excel and the deterministic writer never produce such members.
- The CSV readers decode the whole file before parsing it. Python decodes it
  in chunks as it reads (8,192 bytes at a time), so for an invalid byte beyond
  the first chunk it reports a position within the input it was decoding and
  can report a header problem first; the native reader reports the offset from
  the start of the file and the decoding error first. Both refuse the file
  with exit 1.
- Python's two zipfile warnings (an empty Unicode Path field, and an entry
  whose data reaches a record at its own header) are not printed.

The shared CSV reader removes exactly one UTF-8 BOM. Workbook integrity checks
retain duplicate central-directory entries and read only the parts the Python
gate examines. Cover checking loads its referenced parts lazily. Help checking
compares sparse cached cells without allocating a malformed oversized range.
All three checks remain read-only and create no recalculation evidence.

The retained-evidence verifier checks the eight comparison and two installation
cases, their runner hashes, fixture arithmetic and optional supplied assets.
It preserves the distinction between historical evidence and current workbook
validation. SHA-256 hashing uses the restored sha2 dependency and bounded file
buffers; existing locked package versions are unchanged.

The cached-value gate still drives native Excel through `tools/dump_values.ps1`
and refuses to run while Excel is open. It compares the dump with every cached
value under the same tolerance, error-code map, floor and reporting limits as
the Python gate. A dump that is not valid UTF-8 is decoded whole before rows
are checked, so in a dump larger than one read chunk the decoding error can be
reported ahead of an earlier malformed row, counted from the start of the file.
Captured dumper output that is not UTF-8 fails the run with Python's decoding
message, whatever the exit status, where Python ended with a traceback.
`powershell.exe` is not looked up in the working directory.

The Excel-save sanitiser, the cache refresh and the presentation pass write
through the same deterministic archive writer and reproduce the Python tools'
bytes for the committed workbook, an Excel save of it and every recorded
fixture. The refresh still drives Excel through `tools/refresh_cache.ps1` and
then sanitises the saved file. The presentation pass parses the workbook and
shared-string parts natively: a DOCTYPE is refused and parser errors name the
native reason, where ElementTree accepted an internal DTD and reported its own
position. Unexpected Python exceptions in these writers become one error line
and exit 1.

The self-test example generator writes the committed
`tools/selftest_examples.ps1` byte for byte; printed totals use exact
decimals rounded to Python's 28-digit context. The release bundle tool keeps
its argument handling, checks, messages and provenance schema. Its seven
static gates run as native child commands in the checkout but are still
recorded under the `python tools/...` command names the provenance schema
fixes, so bundles from either tool verify with the other. Help and usage text
is fixed at 80 columns where argparse followed the terminal width, and the
Git blob SHA-1 is computed locally rather than through a new dependency.

`tools/pyxirr_comparison.py` stays in Python: it exists to compare Ozzit with
pyxirr, an independent Python library, and a native runner would have to
replace that live computation with pinned reference values.

The thirteen postbuild passes run as `ozzit <pass>` with their usual
arguments. Their text tables (swap anchors, function sources, About rows and
palette maps) are exported once from the Python passes into
`src/data/postbuild/*.json` and embedded, so no anchor is retyped. The palette's
hue remap reproduces Python's `colorsys` arithmetic and half-even rounding. The
lease pass's signature pattern uses atomic groups in place of possessive
quantifiers. Python exceptions these passes did not catch (a missing
relationship, part or list entry) become one FAIL line and exit 1.

A differential fuzzer run against the Python tools on 20 October 2026 found
three differences that are now fixed. The reader takes the central directory
from the `size_cd` bytes before the end record, as zipfile does, so a wrong
directory size is refused where it was accepted; the end record's disk numbers,
entry counts and comment length are ignored as zipfile ignores them. Workbook
XML refuses character references to surrogates and code points above
U+10FFFF, as expat does. Float output breaks an exact tie between two shortest
digit strings to the even digit, as CPython's `repr` does. The source check's
collapsed-default scan now nests only parentheses and braces, as Python's does,
so an unmatched `]` no longer adds a finding. Review of these repairs found two
more inputs the reader accepted and zipfile refuses: a member whose recorded
compressed data lies past the end of the file, and corrupt deflate data after
the bytes a member needs. Both are now refused.

These notes do not claim the port or its differential qualification is complete.
