# 0113 — Alternative solutions in a configurator

**Status:** Accepted and implemented (extends [ADR 0034](0034-configurators.md); item 2 of what
[ADR 0112](0112-supplier-catalogues.md) left open)

**Context.** A configurator of ADR 0034 gives one answer: one set of values and one tree of
quotation lines. Often the same inputs can be met in more than one way: a cheaper build and a
sturdier one, one supplier's range or another's, a standard part or a made one. The designer knows
which is better under which circumstances, and the salesperson should see the options next to each
other and may still prefer another. What makes a solution better is the installation's knowledge
and does not belong in the public version; the mechanism does.

**Decision.**

1. **Solutions in the definition.** A definition may list up to eight `solutions`, each with an
   `id`, a `label` (with `help` and `translations`), and two optional project formulas: `when`
   (whether the solution can be offered with these inputs; default yes) and `score` (a number;
   higher is better).

2. **One evaluation per solution.** The whole definition is evaluated once per solution, with the
   id of that solution as the name `solution` in every formula, template, condition, product
   filter and validation. Nothing else is new in the language: an output rule belongs to a
   solution by `"when": "solution == 'sturdy'"`, a computed value differs by
   `solution == 'sturdy' ? 'BIG' : 'SMALL'`. `when` and `score` are evaluated at the end of their
   own run, so they can read anything that run computed, a total or the longest
   `supply.lead_time_days` for example. A definition without solutions is evaluated as before and
   does not know the name; with solutions, `solution` is reserved and cannot name a field.

3. **Recommendation.** Among the applicable solutions the recommended one is the first of: those
   without error issues before those with, then the highest score (a solution without a score
   after every scored one), then the order of the definition.

4. **Choice.** `inputs.solution` names the user's choice; without it the recommended solution is
   used. It is saved with the configuration like every other input, so a quotation is made from
   the lines of the solution in use. A choice that no longer applies stays in use and gives an
   error issue `solution_not_applicable`, which blocks the quotation: nothing is replaced behind
   the user's back. An id the definition does not have is ignored with a warning
   `solution_ignored`. When no solution applies, the first is shown with an error `no_solution`.

5. **Result.** The evaluation is that of the solution in use (`solution`), as before, and lists
   every solution in `solutions`: `id`, `label`, `applicable`, `score`, `recommended`, `selected`,
   the number of `errors`, and its own `lines` and `issues`. Product names of all lines are
   localized. `steps` is the sum over the runs; each run has the budget of ADR 0034.

6. **Screens.** The runner (Flutter and web) shows the solutions above the result with score,
   recommendation and state; choosing one re-evaluates. The Flutter builder edits the solutions
   on the General tab and offers `solution` in the name completion; the web builder edits them as
   JSON.

**Alternatives considered.**

* *Solutions only on output rules* (a list of solution ids per rule, one evaluation). Cheaper,
  but values could not differ per solution, so neither could validations, comments or scores
  that depend on them.
* *A search over candidates* (a formula yields candidate records; the engine expands each).
  More general, and it needs a second evaluation model. Enumerated solutions cover the cases at
  hand; a field with `options_from` already ranks candidates of one value.
* *Replace an inapplicable choice by the recommendation.* Convenient, and it would change a saved
  configuration's lines without anybody deciding so.

**Consequences.**

* A definition with n solutions costs n evaluations per request and its result carries n line
  trees; hence the limit of eight.
* Pins of overridable values apply in every solution and may be stale in some.
* Scores are the designer's formulas. With `catalog.purchase_prices` they can be a margin; the
  score is shown to the user, so the caution of ADR 0112 about shown values applies.
* Clients that ignore `solutions` keep working: they see the recommended solution.
