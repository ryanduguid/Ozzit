# Postbuild passes

The v3.0.0 baseline came from a one-shot transform that needed the uncommitted earlier
workbook and stopped at v3.0.0; commit 96b9939 keeps the
script and the byte length and SHA-256 of the input it expects. Later passes start from the
committed `ozzit.xlsx` and `src/`. This directory holds
the ones that are deterministic and safe to re-run.

FY27 help text and the workbook palette are the tracked successors of the one-off
session scripts that produced v3.1.0; they do not read the earlier workbook.

The postbuild commands are native. Their former Python writers and the shared
`workbook.py` helper have retired after their tests moved to Rust. Embedded
tables retain the original values and ordering.

The shared writers create a unique temporary file beside each destination and
close it before replacement. Existing `.tmp` siblings are left alone. On POSIX,
existing permission bits are preserved and new files start with private permissions.
An exception cleans up the writer's temporary file, but a hard process stop may
leave one behind.

The help-correction pass stages all changed files before replacing any of them.
A staging failure leaves the destinations unchanged. Replacements still happen
one file at a time, so a later replacement failure can leave earlier changes in
place. Run postbuild passes one at a time; unique staging does not prevent lost
updates from concurrent edits.

## Run order

Build the native tools once with
`cargo build --locked --release --manifest-path tools/ozzit/Cargo.toml`; each command
below keeps the arguments of the Python pass it replaces. Rust tests cover their
apply, validation, output, help text, palette, insertion, refusal, recovery and
byte-no-op contracts.

```bash
tools/ozzit/target/release/ozzit fy27_help_text ozzit.xlsx src
tools/ozzit/target/release/ozzit workbook_palette ozzit.xlsx
tools/ozzit/target/release/ozzit gst_help_text ozzit.xlsx src
tools/ozzit/target/release/ozzit strip_revision_history ozzit.xlsx src
tools/ozzit/target/release/ozzit help_corrections ozzit.xlsx src
tools/ozzit/target/release/ozzit aasb16_leases ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit rate_date_helpers ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit working_capital_days ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit ato_benchmarks_rate_lookup ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit variance_fy_periods ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit level_payment_corkscrew_rate ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit payg_withholding ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit finance_journals ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit cgt_parcels ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit income_tax ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit div7a_min_repayment ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit margin_scheme_gst ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit fbt_gross_up ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit depreciation_pools ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit index_factor_bullet_loan ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit valuation_sensitivity ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit check_rollup ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit ageing_difference ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit balancing_adjustment ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit division_296 ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit lump_sum_arrears ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit income_tests ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit div7a_schedule ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit profit_allocation ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit division_296_projection ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit fbt_car ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit termination_pay ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit meal_entertainment ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit bonus_and_tax_total ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit super_catch_up ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit cpi_inflation ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit commercial_fbt_packaging ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit psi_results_test ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit main_residence_cgt ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit recovery_rate ozzit.xlsx src functions.csv
tools/ozzit/target/release/ozzit cover_label ozzit.xlsx
tools/ozzit/target/release/ozzit compile_sources ozzit.xlsx src --index=functions.csv
tools/ozzit/target/release/ozzit build_module src oz.txt
tools/ozzit/target/release/ozzit remove_residue ozzit.xlsx
tools/ozzit/target/release/ozzit sync_afe_store ozzit.xlsx src
tools/ozzit/target/release/ozzit generate_selftest_examples src
tools/ozzit/target/release/ozzit help_links ozzit.xlsx src
tools/ozzit/target/release/ozzit sheet_names ozzit.xlsx
tools/ozzit/target/release/ozzit sanitise_workbook ozzit.xlsx   # always last, after any Excel save
```

The templates take the colour roles alone, without the Ozzit-specific folds:

```bash
tools/ozzit/target/release/ozzit workbook_palette --template templates/13-week-cash-flow-forecast.xlsx
tools/ozzit/target/release/ozzit workbook_palette --template templates/retention-reconciliation.xlsx
```

After `ozzit refresh_cache` has saved the workbook through Excel, run
`ozzit remove_residue` again and then `ozzit sanitise_workbook`:
an Excel save leaves named cell styles unused, renumbers the worksheet parts and
splits long string literals, and those 2 passes put the file back into the
state every gate expects. The save can also rewrite number literals in defined
names (on 27 November 2026 it wrote `1E13` as `10000000000000` in 12 of them),
which `ozzit workbook_source capture` refuses with 'formula layout exceeds
source'. Run `ozzit compile_sources` before those 2 passes: it writes the
source form back over each changed name and leaves cached values alone.

All postbuild passes are idempotent: on a current workbook each reports
`already applied` and writes nothing. A workbook whose anchors do not match the recorded counts
fails loudly rather than writing a partial result.

## Changing a function

Edit its definition in `src/`, then run `ozzit compile_sources`. It renders every
published definition into the form the workbook stores, proves the rendering
reproduces its source through the native source comparison, writes only the
definitions that changed over the defined names that ship, sets each Name Manager
comment from the source header, and with `--index` regenerates `functions.csv`. The
compiler never touches a cached value: a change that alters what a demonstration cell
computes still needs `ozzit refresh_cache`, and `ozzit verify_cache` is the gate
that proves it. `--check` reports what would change without writing. A help change is a
cached-value change too: the table each demonstration sheet's `=oz.Nameλ()` anchor spills
is cached on the sheet, and the compiler leaves that cache as Excel last wrote it.
`ozzit verify_help_spills` reports, without Excel, which cached helps no longer match
their definitions; `ozzit refresh_cache` in Excel is what refreshes them, and
`ozzit verify_cache` proves the result.

`remove_residue` drops what nothing in the workbook reads (the hidden FMTs sheet, the
per-sheet custom properties, the stale custom-function declaration on the Excel Labs
reference, unused differential formats and named styles) and freezes the label columns
on the 6 wide demonstration sheets. It is native only, with its former Python
assertions covered by Rust tests. `help_corrections` is also native only; its Rust
tests preserve staging, temporary siblings and the explicit AFE sync order.
`sync_afe_store` then copies all 6 `src/`
modules into the workbook's Advanced Formula Environment store; this step is required
after any pass that changes `src/`. `generate_selftest_examples` rewrites the native
self-test's generated assertions from the help, and the tool tests fail when that
fragment is stale. After the last pass, `ozzit native_checks` rewrites
`docs/native-checks.csv` from the workbook, `functions.csv` and both self-test
scripts; the tool tests fail when that record is stale too. The FY27 and palette passes
record the v3.0.0 → v3.1.0 swaps. The GST help pass records a later insert against the
committed v3.1.0 workbook and `src/`. The revision-history pass removes the
per-function REVISIONS blocks, the Advanced Formula Environment copies of them and
the workbook's creator credit; it resynchronises the AFE store itself, so it must
run after any text pass that touches `src/`. A build that starts from the earlier
workbook still emits those blocks at v3.0.0, so this pass is what removes them. The
help-corrections pass is the last of the repair passes: it repairs the functions that shipped
disagreeing with their own inline help. Two of the corrected examples are spilled onto
demonstration worksheets, so it rewrites the cells caching that spill. It also
corrects the retention-ratio demonstration formula in `oz.FinancialRatios!A61`,
leaving its value and B61's formula-text cache for native Excel to refresh. Five of the
corrected statements are also typed into label and description cells that no formula
feeds, so it rewrites those shared strings too. The rate and date helpers pass runs
after it: it adds 4 functions (`oz.PeriodRateλ`, `oz.AnnualRateλ`,
`oz.DayCountRateλ` and `oz.DateDifλ`) on the same pattern as the AASB 16 pass, except
that it renders the stored forms through the shared native compiler rather than carrying a
renderer of its own. The working-capital days pass follows it on the same pattern: it adds 4 ratio
functions (`oz.ReceivableDaysλ`, `oz.PayableDaysλ`, `oz.WIPDaysλ` and
`oz.CashConversionCycleλ`) and their rows in the Ratios About table. The ATO benchmark
and rate pass adds 5 ratio functions that restate the ATO's
tax return benchmark ratios (`oz.ATOTurnoverλ`, `oz.ATOBenchmarkRatioλ`,
`oz.ATOTotalExpensesRatioλ`, `oz.ATOCostOfSalesRatioλ` and `oz.ATOLabourRatioλ`) under
a new heading in the Ratios About table, and `oz.RateAtDateλ` to the Dates group. Its
blocks go before the ones the 2 earlier passes appended, so their own contract tests
still find them at the end of each module. The variance and financial-year period pass
exists only as the native `ozzit variance_fy_periods`: it adds
`oz.Varianceλ`, `oz.VariancePctλ` and `oz.YearToDateλ` under a new REPORTING heading in
the Financial About table, before the rate helpers' blocks, and `oz.FinancialMonthλ` and
`oz.FinancialQuarterλ` to the Dates group after `oz.DateDifλ`, before `oz.RateAtDateλ`'s
block. Its Dates rows go above `oz.FinancialYearλ`'s, because the help-corrections pass
recognises its own result by that row closing the table. The level payment and rate
corkscrew pass exists only as the native
`ozzit level_payment_corkscrew_rate`: it adds `oz.LevelPaymentλ` and `oz.CorkscrewRateλ`
under a new LOANS heading after the REPORTING rows of the Financial About table, with
their blocks after the variance pass's and before the rate helpers'. The PAYG withholding
pass exists only as the native `ozzit payg_withholding`: it adds
`oz.PAYGWithholdingλ` under a new PAYG WITHHOLDING heading after the LOANS rows of the
Financial About table, with its block after the variance pass's and before the level
payment pass's. The finance contract pass is the last text pass and exists only as the
native `ozzit finance_journals`: it adds `oz.LeaseJournalλ`, `oz.HPScheduleλ`,
`oz.HPJournalλ` and `oz.FinanceCompareλ` under a new FINANCE CONTRACTS heading after the
PAYG WITHHOLDING rows, with their blocks before the PAYG pass's, so that pass's contract
test still finds its block just before the level payment pass's. The capital gains pass is
the native `ozzit cgt_parcels`: it adds `oz.CGTParcelsλ` and `oz.NetCapitalGainλ` under a
new CAPITAL GAINS heading after the FINANCE CONTRACTS rows, with their blocks before the
finance contract pass's, for the same reason. The income tax pass is the native
`ozzit income_tax`: it adds `oz.IncomeTaxλ` under a new INCOME TAX heading after the
CAPITAL GAINS rows, with its block before the capital gains pass's. The Division 7A pass is
the native `ozzit div7a_min_repayment`: it adds `oz.Div7AMinRepaymentλ` under a new
DIVISION 7A heading after the INCOME TAX rows, with its block before the income tax
pass's. The margin scheme pass is the native `ozzit margin_scheme_gst`: it adds
`oz.MarginSchemeGSTλ` after the `oz.GSTAddλ` row of the Financial About table, with
its block before the Division 7A pass's. The FBT pass is the native `ozzit fbt_gross_up`:
it adds `oz.FBTGrossUpλ` under a new FRINGE BENEFITS TAX heading after the DIVISION 7A
rows, with its block before the margin scheme pass's. The pools pass is the native
`ozzit depreciation_pools`: it adds `oz.LowValuePoolλ` and `oz.SmallBusinessPoolλ` under a new
DEPRECIATION POOLS heading after the FRINGE BENEFITS TAX rows, with their blocks before the FBT
pass's. The index factor and bullet loan pass is the native `ozzit index_factor_bullet_loan`:
it adds `oz.IndexFactorλ` and `oz.BulletLoanλ` under a new INDEXING AND DEBT heading after the
DEPRECIATION POOLS rows, with their blocks before the pools pass's. The valuation and sensitivity
pass is the native `ozzit valuation_sensitivity`: it adds `oz.FCFFBridgeλ`, `oz.WACCλ` and
`oz.SensitivityGridλ` under a new VALUATION heading after the INDEXING AND DEBT rows, with their
blocks before the index factor pass's. The check roll-up pass is the native
`ozzit check_rollup`: it adds `oz.CheckRollUpλ` to Essentials and its copy
`oz.CheckRollUpUλ` to Utilities, each after the module's `IsInList` row and with its block
before the module's `RangeToDA` block. The debtor ageing and difference check pass is the
native `ozzit ageing_difference`: it adds `oz.AgeDebtorsλ` and `oz.DifferenceCheckλ` under a
new CHECKS AND AGEING heading after the VALUATION rows, with their blocks before `FCFFBridgeλ`. The balancing
adjustment pass is the native `ozzit balancing_adjustment`: it adds `oz.BalancingAdjustmentλ` under a
new ASSET DISPOSALS heading after the CHECKS AND AGEING rows, with its block before `AgeDebtorsλ`. The
Division 296 pass is the native `ozzit division_296`: it adds `oz.Division296Taxλ` under a new
SUPERANNUATION heading after the ASSET DISPOSALS row, with its block before `BalancingAdjustmentλ`. The
lump sum arrears pass is the native `ozzit lump_sum_arrears`: it adds `oz.LumpSumArrearsOffsetλ`
under a new TAX OFFSETS heading after the SUPERANNUATION row, with its block before `Division296Taxλ`. The
income tests pass is the native `ozzit income_tests`: it adds `oz.IncomeTestλ` after the
`LumpSumArrearsOffsetλ` row, with its block before `LumpSumArrearsOffsetλ`'s. The Division 7A
schedule pass is the native `ozzit div7a_schedule`: it adds `oz.Div7AScheduleλ` after the
`Div7AMinRepaymentλ` row, with its block before `IncomeTaxλ`'s. The professional firm
profit allocation pass is the native `ozzit profit_allocation`: it adds `oz.ProfitAllocationλ`
after the `IncomeTaxλ` row, with its block before `CGTParcelsλ`'s. The PSI results test pass is the
native `ozzit psi_results_test`: it adds `oz.PSIResultsTestλ` after the `ProfitAllocationλ` row,
with its block before `FBTLoanλ`'s. The cover-label pass is
one swap in `xl/sharedStrings.xml`:
Cover!A3 kept reading 20 August 2026 and 130 functions after 3 cuts, and
`ozzit verify_cover` now keeps that label equal to `functions.csv` and the
changelog's current cut. The pass accepts any earlier label it records, so it also
carries the count from 133 to 137 for the working-capital functions, to 143 with the
v3.5.0 cut date for the ATO benchmark and rate functions, to 148 for the variance
and financial-year period functions, to 150 for the level payment and rate corkscrew,
to the v3.6.0 cut date of 14 November 2026, to 151 for PAYG withholding, to the
v3.7.0 cut date of 18 November 2026, to 155 for the finance contract functions, to 157
for the capital gains functions, to 158 for income tax, to 159 for the Division 7A
minimum yearly repayment, to 160 for margin scheme GST, to 161 for the FBT gross-up, to 163 for the depreciation pools, to 165 for the index factor and bullet loan, to the v3.8.0 cut date of 24 November 2026, to 168 for the valuation and sensitivity functions, to 170 for the check roll-up, to 172 for the debtor ageing and difference check, to 173 for the balancing adjustment, to 177 for the Division 7A loan schedule, to the v3.9.0 cut date of 1 December 2026, to 181 for the car fringe benefit functions, to the v3.10.0 cut date of 4 December 2026, to 183 for the termination pay functions, to the v3.11.0 cut date of 5 December 2026, to 185 for the meal entertainment functions, to 188 for the bonus withholding, bonus pool and individual tax total functions, to 189 for the superannuation catch-up concessional cap function, to the v3.14.0 cut date of 18 December 2026, to 194 for the CPI inflation and lease escalation functions, to 199 for the commercial FBT, salary packaging and novated lease functions, to the v3.15.0 cut date of 19 December 2026, to the v3.16.0 cut date of 20 December 2026 and to 200 for the personal services income results test function.

## What is intentionally not here

**The FY27 cell-date shift** (`tools/postbuild/fy27_dates.ps1` in the v3.1.0 session) is
not re-runnable and is not ported. It computed each sheet's month offset from the sheet's
*current* earliest date and rewrote cells through Excel COM, so its result depends on the
workbook's state at the moment it ran. Two runs from different starting states give
different bytes. The historical builder stops at v3.0.0. The [current text baseline](../../docs/workbook-source.md) records the resulting date cells and their native caches explicitly and regenerates the reviewed workbook byte for byte.

The one-off scripts that produced v3.1.0 remain in the session record; the FY27 and
palette passes here are the parts of that work that are deterministic. The GST help pass
is a later committed-input insert, not a regeneration from the earlier workbook.
