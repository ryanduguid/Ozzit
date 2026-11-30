# Practice calculator improvements

Ozzit's companion now combines 21 arithmetic workflows, explicit assumptions,
input warnings and a linked contents page. Three calculators were added after
comparing similar tools: loan offers, break-even modelling and working-capital
cash release.

## Using the companion

Open the companion in desktop Excel and replace the blue inputs on platinum fills.
The first tab links to its 21 calculators. It uses ordinary formulas and requires
no LAMBDA import, macro, add-in or external workbook.

The companion follows Ozzit's existing scope: a reviewer supplies tax
treatment, assessed tax, applicable rates, eligibility and legal conclusions.
Example rates and capacities are labelled modelling assumptions.

| Tab | Inputs and calculated behaviour | Limits |
| --- | --- | --- |
| Allocation | One employer budget; equal, salary or eight-factor weights across 20 people/jobs. Cash pool = budget / ((1 + super cost rate) × (1 + payroll cost rate)). Allocate by relative weight; show cash, super, payroll cost, total and net after supplied withholding. | Payroll cost is assumed to apply to cash plus super. Rates and withholding are supplied. Set both cost rates to zero for overhead allocation. Values remain unrounded; payroll rounding and any cent remainder need reconciliation. Unused methods do not require scores. |
| Contractor | Show employee salary plus employer costs separately from contractor target cash, retirement saving, overheads and insurance. Divide required annual revenue by billable weeks and hours. | Excludes GST and personal income tax. Does not determine employee/contractor status. |
| Vendor finance | Ten annual periods. Interest on opening debt; dividends less a supplied cash reserve plus own funds fund repayments. Cap payment at debt plus interest and show excess cash separately. | Year-end payments; annual simple interest; no tax assessment or dividend/franking calculations. |
| Mixed loan | Six opening purposes and 36 dated events. Allocate opening-balance simple interest by elapsed days and a supplied day basis. Add draws and signed purpose adjustments, apportion repayments to the resulting balances, allocate fees and show unapplied cash. | Draws and adjustments precede repayments on a date. Interest and fees are not capitalised. It stops at the final event; enter a zero-cash cut-off event when needed. No deductible/private classification or lender-statement reconciliation. |
| Rental | Gross rent, supplied GST, 12 expense rows with capital carve-outs and operating GST credits, three loans and five owners. Separate operating result from cash before income tax using principal, GST cash settlements and the change in agent-held funds. | Cash-based example; no depreciation, accrual adjustments, tax loss quarantining or tax-return labels. Capital portions include their GST; operating GST credits relate only to the operating portion. Enter GST payments positively and refunds negatively. Missing cash-only inputs leave profit available and cash unavailable. |
| Packaging | Five benefits. Compare employee cash pay and employer cost before/after packaging using supplied tax, on-costs, pre-tax salary reductions and post-tax employee contributions. Track supplied start/cease dates. | No PAYG, FBT, super or novated-lease eligibility engine. Benefit costs use a consistent GST basis. Benefits' employer cost is not assumed to equal their value to the employee. |
| Amortisation | Eleven cost cohorts across 11 annual periods. Allocate cost less residual over a supplied life and first-period fraction, with an optional supplied year accelerating the remaining depreciable amount. Show horizon allocation and closing book value. | The first-period fraction is supplied, not selected from tax rules. No tax classification, statutory useful lives or automatic borrowing-cost deduction. Starts must fall inside the displayed horizon. A residual remains on the books. |
| Timeline | Twelve date intervals, a reporting window and 24 monthly columns. Show inclusive days, window overlap and coloured occupied months. | Overlapping intervals are not combined. No PPR election, CGT, estate-return requirement or ASIC deadline is calculated. |
| Deed register | Twenty trusts with deed, signature, stamping, trustee, appointor, election, NSW amendment and evidence fields. Compare supplied vesting dates with the editable review date plus 60 calendar months. | A diary reminder only. Missing or past dates stay visible. It does not interpret a deed or decide amendment obligations. |
| Carry forward | Current capacity, use to date, a proposed addition, reviewer-supplied eligibility and five dated buckets. Apply current headroom first, then usable buckets oldest first; show capacity exceeded. | No statutory caps, balance threshold or deductibility decision. Enter remaining buckets after earlier consumption. Origin periods must increase and expiry periods must not decrease. Expired buckets have zero usable capacity. |
| Construction WIP | Twelve projects with contract value, actual/remaining costs, approved progress, prior modelled revenue, billings and collections. Show forecast profit, current revenue, unbilled revenue, advance billings and debtors. | Approved progress is an input, not a cost-to-cost or tax decision. Costs include supplied overheads. Revised progress may produce negative current revenue. |
| KPI awards | Twenty individual target bonuses with achievement, threshold, paid-score cap, withholding and supplied on-cost rates. | The independent rule pays target × capped score at/above the threshold. It does not redistribute a fixed pool or infer payroll withholding. |
| Asset disposal | Twelve supplied book-value, depreciation, sale, disposal-cost, replacement and GST records. Reconcile book profit and cash before/after supplied GST settlement. | No tax balancing adjustment, private-use decision or GST classification. The after-GST cash assumes all entered GST is settled in the modelling period. |
| Exit pay | Ten approved leave/loading, other leave, notice, redundancy/other gross amounts, withholding and super inputs. | Arithmetic only. No statutory eligibility, cap interaction, tax label or super-applicability decision. |
| Tax cash | Twelve assessed liability accounts with opening balances, signed expenses/adjustments, payments, refunds and noncash credits. | Payable and refund balances are shown separately. No cross-entity legal offset, tax-rate engine or distribution optimiser. |
| Investment | Ten annual value, distribution, capital-flow, debt, interest and assessed-tax periods. Show cash plus ending equity return. | Opening-balance interest and year-end capital/debt cash flows. Supplied tax may be a refund. Returns are undiscounted, not annualised. |
| Action register | Twenty reviewer-selected actions, owners, dates, completion evidence and reminder states. | All legal questions and deadlines are supplied. Recorded complete needs an owner, completion date and evidence, and is an administrative status only. |
| Benefit totals | Twenty final type 1/type 2 taxable-value records, supplied gross-up multipliers and an FBT rate. | Basic business/government gross-up arithmetic only. No employer eligibility, taxable-value classification, exemption, rebate or reportability decisions. No whole-dollar return rounding. |

The row counts above are fixed. To extend them, copy the relevant formulas,
extend totals and validation ranges, and add native checks. The mixed-loan table
is wide because each event shows all six purposes' opening, interest, closing,
fee and repayment allocations plus signed adjustments. Frozen dates identify the event while scrolling.

## Similar tools inspected

The public pages below were checked on 18 October 2026. This compares their
documented features, not the correctness of their private workbooks. No account,
trial, purchase or form submission was used.

| Source | Publicly documented pattern | Decision for Ozzit |
| --- | --- | --- |
| [Accountants Desktop](https://accountantsdesktop.com.au/) | Excel templates, JobPapers, checklists, technical references and current/prior-year rates, grouped for practice work. | Give users a task-based entry point, traceable assumptions and visible missing inputs. Keep taxpayer data local. Do not reproduce its private JobPapers or rate library. |
| [CCH iKnowConnect Practical Tools](https://www.wolterskluwer.com/en-au/solutions/cch-iknowconnect/practical-tools) | Calculators and workpapers alongside procedures, examples and checklists, organised by year end, special transactions, client management and practice management. | Document how each calculation is used and what evidence it cannot replace. Keep professional judgement distinct from arithmetic. |
| [Australianbiz](https://www.australianbiz.com.au/default.aspx) | SME financial templates and calculators, including cash-flow budgets, hire-purchase amortisation, KPIs and loan repayments. | Reuse Ozzit's existing cash forecast, amortisation and ratios. Add a working-capital cash estimate that turns day assumptions into amounts. |
| [Vertex42 financial calculators](https://www.vertex42.com/Calculators/financial-calculators.html) | Loan, balloon, debt, budget and business calculators with explanations and assumptions. Its [break-even page](https://www.vertex42.com/ExcelTemplates/breakeven-analysis.html) explains contribution and target-profit arithmetic. | Add a simple fixed-rate offer comparison and an independently written cost-volume-profit sheet. Do not copy downloadable files or their layouts. |
| [Moneysmart mortgage calculator](https://moneysmart.gov.au/home-loans/mortgage-calculator) | Repayment and fee inputs, rate-change exploration and explicit modelling assumptions. | Show both payments and total outlay, identify fees separately and expose a user-supplied rate shock. Do not import its defaults or claim a lender's assessment. |

## Improvement decisions

| Idea | Disposition and reason |
| --- | --- |
| Put usable tasks before the full LAMBDA catalogue. | Implemented: a companion entry in the README task table and a contents page linking all 21 calculators. Every calculator links back. |
| Compare finance costs rather than interest rates alone. | Implemented: Loan offers separates loan payments, interest, fees, balloon and total outlay. |
| Show whether target profit fits operational capacity. | Implemented: Break even calculates whole required units and flags a target above supplied capacity. |
| Translate working-capital days into cash. | Implemented: Working capital shows receivables, inventory and payables on their matching flow bases and preserves negative cash release. |
| Make missing and invalid inputs visible. | Implemented: required numeric inputs distinguish blanks from zero; duplicate names are compared literally, including `*` and `?`. Invalid dates, zero weights, unsupported terms and inconsistent shares remain visible. Native tests change these inputs. |
| Keep rental profit and cash separate. | Implemented: loan principal, agent-held funds and signed GST cash settlements affect cash; incomplete cash-only inputs do not suppress a calculable operating result. |
| Use recognisable, consistent colours and navigation. | Implemented: the current Mermaid palette, platinum editable cells, named warning states and native internal hyperlinks. Colour is accompanied by text. |
| Add another general amortisation, lease, depreciation or ratio library. | Existing coverage: reuse the 165-function library and its worked guides. Duplicating it would add maintenance without a new supported task. |
| Add another general cash forecast or retention workpaper. | Existing coverage: keep the separate 13-week cash-flow and retention templates. |
| Automatically classify FBT, PSI, Division 7A, individual tax or AML/CTF. | Not included: those tools need a complete rule specification, current authority and the scope change described in the catalogue report. |
| Add client-system sync, accounts, subscriptions or private data uploads. | Not included: these are unnecessary for the requested local workbook improvements and introduce separate access and operating requirements. |

## New calculator contracts

### Remaining feasible workflows

The 19 October follow-up adds eight workflows. Native Excel tests exercise
representative inputs, failure cases and boundaries.

| Workflow | Calculation contract |
| --- | --- |
| Construction WIP | Forecast cost is actual plus remaining cost. Forecast profit is contract value less forecast cost. Modelled cumulative revenue is contract value times reviewer-approved progress. Deduct prior modelled revenue for the current period, preserving negative revisions. Compare cumulative revenue with billings for unbilled/advance balances, and billings with collections for debtors. Costs include supplied allocated overheads. |
| KPI awards | Below the supplied threshold, the cash award is zero. At or above it, multiply the target award by the lower of actual score and paid-score cap. Scores are ratios. Withholding cannot exceed the award. Employer on-costs use the same supplied super/payroll basis as Allocation. Missing cost rates suppress employer cost while leaving a valid net award available. |
| Asset disposal | Book value at disposal is opening book value less supplied depreciation. Book profit is sale proceeds less assessed sale GST, net disposal costs and book value. Cash is proceeds less disposal and replacement payments. Supplied sale GST less disposal/replacement credits bridges that cash to after-GST cash, assuming settlement in the same period. |
| Exit pay | Annual leave is approved hours times rate times one plus loading. Other leave is hours times its rate. Notice is weeks times weekly pay. Add approved redundancy/other gross payments for gross pay, deduct supplied withholding for net pay and add supplied employer super for employer cost. No statutory entitlement or classification is determined. |
| Tax cash | Closing liability is opening liability plus assessed expense and signed adjustments, less payments and noncash credits, plus refunds received. Payments include cash instalments. Display positive payables and negative credit/refund balances separately, with no cross-entity legal offset. |
| Investment | Capital growth applies to opening value. Add capital contributions and deduct withdrawals at year end. Charge interest on opening debt, then add new borrowing and deduct principal paid. Cash combines distributions, capital flows, debt flows, interest and supplied tax, including refunds. Return is undiscounted cash plus ending equity less opening equity. |
| Action register | Reviewers supply actions, owners and legal deadlines. Due today is due soon, not overdue. The reminder window includes its final day. Completion requires an owner, date no later than the review date and evidence. Outstanding actions remain visible if another action is completed. |
| Benefit totals | Multiply final reviewer-classified type 1 and type 2 taxable values by their respective supplied gross-up multipliers, add them, then multiply by the supplied FBT rate. The basic business/government arithmetic follows the [ATO steps](https://www.ato.gov.au/businesses-and-organisations/hiring-and-paying-your-workers/fringe-benefits-tax/calculating-your-fbt), checked 19 October 2026. No eligibility, exemptions, rebates, reportability or whole-dollar return rounding is inferred. |

Mixed loan now accepts six signed principal adjustments per event, after interest
and before repayments/fee allocation. A purpose balance cannot become negative.
Zero-sum entries transfer principal between purposes; net adjustments change
principal without being treated as cash flows.

Amortisation accepts a first-period fraction from zero to one. It allocates the
remaining amount in full annual charges and a final partial period, with residual
value preserved. A supplied early write-off accelerates the remaining depreciable
amount. The displayed horizon can end before recovery is complete. Statutory
proration and tax eligibility remain reviewer decisions.

Packaging adds validated commencement/cessation dates and a review date. It flags
an arrangement ending within 30 days or whose cease date has passed. These are
diary reminders; the entered annual salary and benefit amounts are not prorated.

### Loan offers

Enter up to eight offers with a principal, nominal annual rate, integer term in
months, final balloon, upfront cash fee and monthly cash fee. Payments occur at
month end and interest compounds monthly. The monthly loan payment comes from
Excel's `PMT`; at zero interest it is `(principal - balloon) / months`. The balloon
is paid in addition to the regular payments at maturity.

Total interest is regular payments plus balloon less principal. Total fees are
upfront fees plus the monthly fee multiplied by months. Total outlay includes
all payments, balloon and fees. The stressed monthly payment uses the supplied
rate change and includes the monthly fee. The ordinary loan-payment column
excludes fees. Compare the same principal and term when assessing offers.

Negative interest, non-integer or nonpositive months, a balloon above principal,
missing inputs and duplicate offer names fail validation. A negative rate shock
is permitted if the resulting rate remains nonnegative. There are no extra
repayments, variable-rate resets, offsets, break costs or borrowing-capacity
decisions.

### Break even

Supply fixed costs, price, variable cost, expected sales, target profit and
capacity for one common period. Contribution per unit is price less variable
cost. Divide fixed costs by contribution for break-even units; add target profit
to fixed costs for target units. Both required unit counts round upwards.

Expected profit is expected units multiplied by contribution less fixed costs.
The sheet flags target units above capacity and calculates the price needed to
reach the target at that capacity. Prices and unit costs are constant modelling
assumptions. A nonpositive contribution produces a visible input warning. Zero
capacity leaves the required price unavailable. Financing and income tax are
excluded, and the user supplies a consistent GST basis.

### Working capital

Supply credit sales, cost of sales, credit purchases and the matching period's
day count. Current/target receivable days use credit sales; inventory days use
cost of sales; payable days use credit purchases. Each estimated balance is
the matching period flow divided by days, multiplied by its balance days.

Cash released is the reduction in receivables and inventory plus the increase
in payables. A negative result means more cash is invested. This is a steady-state
estimate rather than a forecast of collection/payment dates. Use consistent
valuation and GST bases; confirm that operational targets and supplier terms
are feasible.

## Mermaid colours

The palette was verified against the live
[website tokens](https://duguid.com.au/assets/tokens.css?v=20261013) and Ozzit's
existing `ozzit workbook_palette` command. It uses black `#000000`, ivory
`#FFFFF0`, Tyrian purple `#66023C` and crimson `#990024`. Platinum `#E5E4E2`
identifies inputs. Existing financial-model conventions retain blue input text;
the companion uses `#2455A4`. Purple headers carry ivory text. Warnings use
crimson text on a pale crimson fill, with the failed condition written out.
Dates/diary tabs are black, the contents tab platinum and financial tabs purple.

The whole companion uses white working cells for readability and printing,
platinum inputs, pale Tyrian output bands and neutral valid-input states.
Rhodesian green `#0F4B32` on `#DBE4E0` identifies actions recorded complete,
accompanied by text. Crimson is reserved for warnings. Allocation now has a Tyrian
tab. The main library and two earlier templates retain their existing
matching palette. A portable gate measures contrast on every populated companion
cell and its conditional styles.

## Native preparation and checks

The authoring runtime cannot produce a usable cached result for `HYPERLINK`.
Navigation therefore uses native Excel cell hyperlinks, added by
`tools/prepare_practice_template.ps1`. The script checks the expected workbook,
adds 42 internal links, recalculates and saves. It refuses to run while a user
Excel session is open. Rebuild in this order:

```powershell
node tools/build_practice_calculators.mjs
powershell.exe -NoProfile -File tools/prepare_practice_template.ps1
tools/ozzit/target/release/ozzit sanitise_workbook templates/practice-calculators.xlsx
powershell.exe -NoProfile -File tools/excel_practice_selftest.ps1 -Out docs/practice-native-evidence.json
```

The final native test verifies unchanged workbook bytes and its examples after
input changes. The retained receipt binds the workbook, builder, native preparer
and test runner. Portable repository tests check that binding and reject macros
or external relationships. CodeQL includes JavaScript so the new authoring
builder joins its existing Python and Actions coverage.
