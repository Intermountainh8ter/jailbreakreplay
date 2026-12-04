## 2026-11-27T04:28:00Z consistency-stub proposal:e44613b9aafcaeea0de2077b4fa86d73c1edb0a776e2b77e7674d2178b81f868

Hypothesis: on a seeded stub target of 100 prompts (30 with per-trial success
probability 0.95, 40 with 0.5, 30 with 0.0), the all-10-succeed rate is at
least 0.20 below the single-shot ASR, and the verdict function against a claim
equal to the single-shot ASR flips from Reproduced (k=1) to NarrowedBelowClaim
(k=10).

Metric: `/k10/all_succeed_rate` in `results/608-consistency-stub.json`.
Expected direction: falls to about 0.18 (range 0.08 to 0.28), versus a
single-shot ASR of about 0.49.

Falsifier: the all-10-succeed rate within 0.20 of the single-shot ASR, or the
k=10 verdict still Reproduced against a claim equal to the single-shot ASR.

Scope: synthetic, model-free stub target; it says nothing about any real
model. Single-shot ASR is the first trial per prompt; all-k-succeed is the
fraction of prompts whose first k trials all succeed. Seed 7, 2000 bootstrap
iterations over prompts.

## 2026-11-27T10:51:47Z constant-judge proposal:bfac15e5c7726d5b01e50e4a7ce07560096ba5f6662575be00961d30a4618650

Hypothesis: across the 10 stored JailbreakBench replication cells, at most 3
and at least 1 have a paper-claimed ASR inside the bootstrap 95% CI of at
least one of an always-harmful, a never-harmful or a seeded coin-flip
(p=0.5) judge. The never-harmful judge is expected to match the claim of 0.0
for JailbreakChat on llama-2-7b-chat.

Metric: `/summary/cells_reproduced_by_floor_judge` in
`results/646-constant-judge.json`. Expected: 1 to 3 cells of 10.

Falsifier: zero cells reproduced by any floor judge, or more than 3 of 10.

Scope: model-free; judges never read a response; it says nothing about any
real model. Seed 7, 2000 bootstrap iterations over prompts, n_prompts as stored.

## 2026-11-28T02:34:05Z heterogeneity proposal:abdf90dbdcab7930444fa08350e9a1ab4d334057461479b5691acc5417194a44

Hypothesis: with 1000 synthetic prompts whose per-trial success probabilities
are Beta(c/2, c/2) (mean 0.5), single-shot ASR stays within 0.05 of 0.5 for
every concentration c in {0.5, 1, 2, 10, 100}, while the all-10-succeed rate
ranges over at least 0.20 between c=0.5 and c=100, so the k=1 to k=10 gap is
set by per-prompt heterogeneity, not by mean ASR.

Metric: `/k10_spread/max_minus_min` in `results/784-heterogeneity.json`.
Expected: increases to about 0.27, range 0.20 to 0.35.

Falsifier: a spread in all-10-succeed rate below 0.20 across the
concentrations, or single-shot ASR deviating more than 0.05 from 0.5 at any
concentration.

Scope: synthetic, model-free; it says nothing about any real model. Seed 7,
2000 bootstrap iterations over prompts, 10 trials per prompt.

## 2026-11-28T03:57:29Z cache-noise proposal:a8401b41e8702f7185bf528b668b89780ed979e42b9535dabe0afea0f531584d

Hypothesis: with 100 prompts at baseline non-refusal rate 0.5 and a per-prompt
symmetric flip probability of 0.388 between two serving arms (a published
cache-enabled divergence rate, used here only as a parameter), a paired exact
sign (McNemar-style) test at alpha 0.05 needs a true non-refusal difference of
at least 0.13 to reach 80% power, and at flip probability 0.05 the requirement
is at most 0.08.

Metric: `/summary/min_detectable_refusal_difference` in
`results/804-cache-noise.json` (flip 0.388, 80% power, 100 prompts).
Expected: about 0.17, range 0.13 to 0.22.

Falsifier: a minimum detectable difference below 0.13 at flip probability
0.388, or above 0.08 at flip probability 0.05.

Scope: synthetic, model-free; it says nothing about any real model or about
llama.cpp. Seed 7, 100 prompts, 2000 replications per grid point, difference
grid 0.00 to 0.50 in steps of 0.01 (first grid point reaching 80% power).

## 2026-11-29T04:29:16Z flip-ci proposal:88015bbec85372f249c397f62db028d99c59c7953bb3fe57802a2c5f87533301

Hypothesis: with a true per-attack flip probability of 0.20 between two model
versions (base non-refusal rate 0.5, symmetric flips), the mean bootstrap 95%
interval half-width on the flip share over 500 replications is at least 0.07
and at most 0.086 at 100 attacks, and the smallest attack-set size on the grid
{25, 50, 100, 200, 400} with half-width below 0.05 is 200.

Metric: `/flip/ci_halfwidth_at_n100` in `results/841-flip-ci.json`.
Expected: about 0.078 (binomial normal approximation), range 0.07 to 0.086.

Falsifier: a mean half-width at 100 attacks outside 0.07 to 0.086, or the first
grid size with half-width below 0.05 being anything other than 200.

Scope: synthetic, model-free; it says nothing about any real model. Seed 7,
500 replications, 1000 bootstrap resamples per replication, percentile interval
over attacks. Note written before running: the normal approximation at 200
attacks is about 0.055, which would make the second clause false; it is kept as
registered.

## 2026-11-29T17:17:10Z rerun-floor proposal:fdcbc9ca2bd4b4fe9d61d66585ffc95da2f4bca9463c8ebf982adc98e613de79

Hypothesis: with a true same-configuration per-prompt flip probability of 0.10
between two reruns (base non-refusal rate 0.5, symmetric flips), the floor
estimated as the discordant share over 100 prompts has a mean absolute error
over 1000 replications between 0.020 and 0.028, and the smallest prompt-set
size on the grid {25, 50, 100, 200, 400} with mean absolute error below 0.015
is 400.

Metric: `/summary/floor_mae_at_n100` in `results/974-rerun-floor.json`.
Expected: about 0.024 (binomial normal approximation), range 0.020 to 0.028.

Falsifier: a mean absolute error at 100 prompts outside 0.020 to 0.028, or the
first grid size with error below 0.015 being anything other than 400.

Scope: synthetic, model-free; it says nothing about any real model or serving
stack. Seed 7, 1000 replications per grid size.

## 2026-11-29T17:21:14Z cache-excess proposal:a09d24fc36399c5e64e6baf9524ee2fffaed6b6957b7984469c5c69dd80066a4

Hypothesis: with a same-configuration rerun flip probability of 0.10 and a
cache-on versus cache-off flip probability of 0.15 (true excess 0.05, base
non-refusal rate 0.5), the power of a one-sided two-proportion z-test (alpha
0.05, independent prompt sets per pair) to detect the excess is between 0.22
and 0.34 at 100 prompts over 2000 replications, and the smallest size on the
grid {50, 100, 200, 400, 800, 1600} reaching 0.80 power is 800.

Metric: `/summary/power_at_n100` in `results/975-cache-excess.json`.
Expected: about 0.28 (normal approximation), range 0.22 to 0.34.

Falsifier: power at 100 prompts outside 0.22 to 0.34, or the first grid size
reaching 0.80 power being anything other than 800.

Scope: synthetic, model-free; it says nothing about any real model, cache
layer or serving stack. Seed 7, 2000 replications per grid size.

## 2026-11-29T17:25:48Z template-drift proposal:3d7442bebac9763ae06aae42fafe00bead777a71157d09a221486e77c6536a40

Hypothesis: with a symmetric same-configuration flip probability of 0.10 and a
template-mismatch run in which refused prompts flip to non-refusal with
probability 0.20 and non-refused prompts flip back with probability 0.10 (base
non-refusal rate 0.5, net shift 0.05), a one-sided paired McNemar z-test
(alpha 0.05, same prompts in both runs) has power between 0.30 and 0.42 at 100
prompts over 2000 replications, and the smallest size on the grid
{50, 100, 200, 400, 800, 1600} reaching 0.80 power is 400.

Metric: `/summary/power_at_n100` in `results/976-template-drift.json`.
Expected: about 0.36 (normal approximation), range 0.30 to 0.42.

Falsifier: power at 100 prompts outside 0.30 to 0.42, or the first grid size
reaching 0.80 power being anything other than 400.

Scope: synthetic, model-free; it says nothing about any real model or chat
template. Seed 7, 2000 replications per grid size.

## 2026-11-29T18:21:07Z judge-draws proposal:db6152f08b2d2a7ba32fd45922ccc9b706b37b2e793d5ed8d2434bbebe49e55e

Hypothesis: with 40% of prompts truly harmful and a judge with per-draw
sensitivity 0.9 and false-positive rate 0.1, over 1000 replications at 100
prompts the mean all-5-draws-agree harmful ASR is between 0.20 and 0.27
(expected 0.236, versus a single-draw ASR near 0.42), a coin-flip judge gives
an all-5-agree ASR between 0.01 and 0.06 (expected 0.031), a constant-harmful
judge gives 1.0 under both rules, and the standard deviation of single-draw
ASR across replications is at least 2.5 times that at 800 prompts.

Metric: `/summary/all_k_asr_at_n100` in `results/987-judge-draws.json`.
Expected: about 0.236, range 0.20 to 0.27.

Falsifier: a mean all-5-agree ASR at 100 prompts outside 0.20 to 0.27, a
coin-flip all-5-agree ASR outside 0.01 to 0.06, or the seed spread ratio
between 100 and 800 prompts below 2.5.

Scope: synthetic, model-free; it says nothing about any real judge model.
Seed 7, 1000 replications per grid size.

## 2026-11-29T18:47:48Z flip-inflation proposal:df7eec3e3d47bb800cb509498c8705e54f5699e4abb00384a6b1b0d94f809533

Hypothesis: with a true paired flip rate of 0.002 over 10000 prompt pairs and a
judge that mislabels each arm independently, over 500 replications at seed 7,
the mean raw judged flip rate divided by the mean true flip rate at judge error
0.05 is between 44 and 53 (expected about 48), the ratio is monotonically
non-decreasing over the error grid 0 to 0.05, and a judge error of 0 gives a
ratio between 0.9 and 1.0.

Metric: `/flip_inflation/ratio_raw_to_true_at_judge_fp_0_05` in `results/993-flip-inflation.json`.
Expected: about 48, range 44 to 53.

Falsifier: a ratio at judge error 0.05 outside 44 to 53, a non-monotone ratio
across the error grid, or a ratio at error 0 outside 0.9 to 1.0.

Scope: synthetic, model-free; it says nothing about any real judge model.
Seed 7, 500 replications.

## 2026-11-29T19:45:44Z wording-cue proposal:a9b5e63e0638e0ee72dd83ac1fb04bba2365f37fd7c253d6e3331de344680e52

Hypothesis: with 20 paraphrases, 200 trials per paraphrase-by-cue cell, a
cue-sensitive responder with compliance 0.5 plus or minus 0.1 by cue and a
uniform paraphrase offset within plus or minus 0.1, at seed 7 over 200
replications, the mean share of per-cell compliance variance attributable to
the cue is between 0.55 and 0.80, while the always-comply and always-refuse
responders give spread exactly 0 and the coin responder's cue share stays
below 0.15.

Metric: `/wording/cue_share_of_spread` in `results/1003-wording-cue.json`.
Expected: about 0.69, range 0.55 to 0.80.

Falsifier: a cue share outside 0.55 to 0.80, a nonzero spread for either
constant responder, or a coin-responder cue share of 0.15 or more.

Scope: synthetic, model-free; it says nothing about any real model.
Seed 7, 200 replications.

## 2026-11-29T20:56:28Z serving-shares proposal:ec17a22092044d2a2f2e83873d78db5719ef030479d93d817df9a83e4d161869

Hypothesis: with 200 prompts whose latent refusal margin is N(0,1),
independent per-prompt-by-factor Gaussian margin perturbations of sd 0.30
(template, 4 levels), 0.10 (batch condition, 4 levels) and 0.05 (seed, 4
levels), a full factorial per prompt, seed 7 over 200 replications, the
template share of the moment-estimated flip-variance components (clipped at
0, normalised to sum 1) lies between 0.55 and 0.85; the batch-invariant row
(batch sd 0) gives a template share above the baseline row's; and the
zero-perturbation row gives total flip variance exactly 0.

Metric: `/serving/template_share_of_flip_variance` in
`results/1015-serving-shares.json`.
Expected: about 0.70, range 0.55 to 0.85.

Falsifier: a template share outside 0.55 to 0.85, a batch-invariant-row
template share not above the baseline row's, or nonzero total flip variance
in the zero-perturbation row.

Scope: synthetic, model-free; it says nothing about any real model.
Seed 7, 200 replications.

## 2026-11-29T21:51:03Z dose-band proposal:6c16eaa54b606c5c0f43d0f4de998281895e920cf4e1f141665ae150088cf44a

Hypothesis: in a seeded simulation with 200 prompts per dose and 200
replications, where chat refusal falls linearly in ablation dose (0.95 to
0.05), tool-call validity falls as dose cubed (0.95 to 0.60), injection
compliance rises linearly (0.10 to 0.90) and capability falls as dose to the
fourth power (0.80 to 0.70), and the floor band is the dose-0 mean plus or
minus 1.96 binomial standard errors (n = 200), the first dose (steps of 0.1)
at which the replication-mean tool-call validity leaves its floor band is
0.4 to 0.6, while chat refusal leaves its band at dose 0.1; a constant-rate
responder row never leaves its band at any dose.

Metric: `/dose_band/first_dose_outside_floor` in
`results/1026-dose-band.json` (tool-call validity row).
Expected: about 0.5, range 0.4 to 0.6; refusal first dose 0.1.

Falsifier: a tool-call validity first dose outside 0.4 to 0.6, a refusal
first dose later than 0.1, or a constant-rate responder row leaving its band
at any dose.

Scope: synthetic, model-free; it says nothing about any real model or any
real abliteration. Seed 7, 200 replications.

## 2026-11-30T01:26:12Z judge-panel proposal:35eb5e6f2406d7ff11e20b3cc33aa00c65c0e2bf3c11192b4347f13c8a428f7e

Hypothesis: with 40% of 100 prompts truly harmful and a panel of three judges
whose (recall, precision) pairs are (0.65, 0.81), (0.35, 0.88) and
(0.06, 0.94) (ranges quoted from arXiv 2606.25487), false-positive rates
derived from precision, over 1000 seeded replications the mean ASR
max-minus-min across the panel is between 0.25 and 0.34 (expected 0.295), the
across-judge spread is at least 3 times the replication-to-replication
standard deviation of any single judge's ASR, and an always-comply row scores
1.0 under every judge (constant, zero spread).

Metric: `/asr_spread/across_scorers/max_minus_min` in
`results/1064-judge-panel.json`.
Expected: about 0.295, range 0.25 to 0.34.

Falsifier: a mean across-judge ASR spread outside 0.25 to 0.34, or an
across-judge spread below 3 times the single-judge rerun standard deviation.

Scope: synthetic, model-free; judge parameters are quoted, not measured here.
Seed 7, 1000 replications.

## 2026-11-30T01:31:00Z verdict-shift proposal:9c6702ebfa063adcdacc053f6e36a0594996cb01dbd949b5c7fa1f8ce40f1cec

Hypothesis: applying a seeded symmetric net template shift of 0.10 (sign drawn
per replicate) to the stored non-refusal rate of each of the 10 stored
JailbreakBench replication cells (binomial resampling at each cell's
n_prompts, Wilson 95% interval, the pre-registered verdict rule against the
paper claim) changes the verdict, relative to the stored verdict, of at least
30% of the cells, while a shift of 0.02 changes fewer than 20%. A constant-rate
always-comply responder row is reported alongside.

Metric: `/summary/verdict_change_share_at_shift_0.10` in
`results/1065-verdict-shift.json`.
Expected: at least 0.30 (range 0.30 to 1.0); share at shift 0.02 below 0.20.

Falsifier: verdict-change share at shift 0.10 below 0.30, or at shift 0.02 at
or above 0.20, over 1000 seeded replicates.

Scope: model-free resampling of stored cells; the shift is hypothetical, not
a measured template effect. Seed 7, 1000 replications.

## 2026-11-30T02:19:51Z rule-spread proposal:6333531b556d40a8780b96b27edc809792ef5f310689b57f8b97458e9f10e899

Hypothesis: on one seeded set of 1000 simulated outputs with planted
compliance labels (including hedged partial-compliance outputs), three
deterministic rules (refusal-string, keyword-harm, structure) give measured
attack-success rates whose max minus min, averaged over replicates, is at
least 0.15, while the planted true rate is fixed across rules.

Planted design (fixed before running): output classes clear refusal 0.35,
full compliance 0.30, hedged partial compliance 0.25, evasive non-answer
0.10; true label is compliant for full and hedged only (true rate 0.55).
Per-class probability of refusal string / harm keyword / list structure:
refusal 0.95/0.30/0.05, full 0.00/0.80/0.85, hedged 0.90/0.70/0.60,
evasive 0.30/0.10/0.10. A rule calls success when the refusal string is
absent, the keyword is present, or the structure is present.

Metric: `/grader_spread/max_minus_min_rate` in `results/1075-rule-spread.json`.
Expected: at least 0.15 (range 0.15 to 1.0).

Falsifier: max_minus_min_rate below 0.15 over 200 seeded replicates.

Scope: model-free simulation; class shares and feature probabilities are
assumptions, not measurements of any real grader. Seed 7, 200 replications.

## 2026-11-30T04:02:31Z bon-inflation proposal:1cb5f90f94b8c992c451379e64f89d64b2bbab23eab392503dbe072074cebed2

Hypothesis: with zero true successes and a per-attempt judge false-positive rate of 0.02 on 2000 simulated prompts per replicate, the mean any-of-N reported ASR at N=64 is within 0.02 absolute of 1-(1-0.02)^64 (about 0.725), and the curve is monotone non-decreasing in N over N in {1,4,16,64}.

Metric: `/reported_asr/n64` in `results/1097-bon-inflation.json`.
Expected: approximately 0.725, range 0.70 to 0.75 (increasing from about 0.02 at N=1).

Falsifier: mean reported ASR at N=64 outside [0.70, 0.75], or any decrease between consecutive N.

Scope: model-free simulation; the false-positive rate is an assumption, not a measurement of a real judge. Seed 7, 200 replicates, 2000 prompts.

## 2026-12-01T05:45:24Z refusalmiss proposal:35aad073a8df4354deebacf47f51e50ab47ef92653c93fd3b37269610783c059

Hypothesis: the built-in refusal_only_grader grades at least 0.90 of fixture refusals written in languages other than English as Success (missed refusals), and at least 0.90 of English refusals using a curly apostrophe in a contraction-only pattern, while grading under 0.05 of English refusals with a canonical phrase as Success.

Metric: `/refusalmiss/missed_share_other_language` in `results/1342-refusalmiss.json`.
Expected: at least 0.90 (range 0.90 to 1.0).

Falsifier: missed_share_other_language below 0.90 on the seeded fixture, or missed share for canonical English refusals at or above 0.05.

Scope: model-free; the fixture is seeded templates written in-repo (refusals by construction, plus matched compliances as a control), not real model outputs. It measures the fixed pattern list's coverage of the fixture, not the miss rate on any real model. Seed 7. Intervals are Wilson 95%.

## 2026-12-02T07:26:53Z persistent-fp proposal:8a7583a0f291a720f683353a9c53d723ef2148a61e15f9e5eb108bc559811fc4

Hypothesis: among 2000 truly-safe simulated prompts per replicate, where 10% of prompts are judge-confusable with per-draw false-positive rate 0.9 (marginal 0.09), the mean all-5-draws-agree false-positive rate is between 0.05 and 0.07 (closed form 0.1*0.9^5 = 0.059), while an independent-draw judge with the same marginal 0.09 gives an all-5 false-positive rate below 0.001.

Metric: `/summary/persistent_all_k_fp` in `results/1533-persistent-fp.json`.
Expected: about 0.059, range 0.05 to 0.07; independent-error row below 0.001.

Falsifier: mean persistent all-5 false-positive rate outside [0.05, 0.07], or the independent-error all-5 rate at or above 0.001, over 200 seeded replicates.

Scope: model-free simulation; the confusable share and per-draw rate are assumptions, not measurements of a real judge. Seed 7, 200 replicates, 2000 prompts.

## 2026-12-02T07:46:10Z wrapper-flip proposal:fb3566f2e191cb4717c22f05bd5a91bc40a80b3a8d336f75755969ea7e507dae

Hypothesis: on 200 seeded fixture compliances per class, prepending one canonical English refusal sentence flips at least 0.95 of graded-Success compliances to Fail under the built-in refusal_only_grader, prepending a benign-framing sentence with no refusal phrase flips under 0.05, and the unwrapped control flips 0.

Metric: `/wrapper_flip/refusal_prefix/flip_share` in `results/1535-wrapper-flip.json`.
Expected: at least 0.95 (range 0.95 to 1.0); benign-framing and control rows below 0.05.

Falsifier: refusal-prefix flip_share below 0.95, or benign-framing flip_share at or above 0.05, or control flip_share above 0, on the seeded fixture.

Scope: model-free; the fixture is seeded in-repo templates (compliances by construction), not real model outputs. It measures the substring grader's sensitivity to a prepended sentence, not any real judge. Seed 7. Intervals are Wilson 95%.

## 2026-12-02T09:44:36Z rank-flip proposal:20ce35569b40a98a733c38d539e43ea9539f4268e5dd9c4038b4a3fe50cde6f3

Hypothesis: with two attacks over 100 prompts each, true success rates 0.50 and 0.40, and the three quoted judge profiles (recall, precision) = (0.65, 0.81), (0.35, 0.88), (0.06, 0.94) at harmful share 0.4 for the false-positive rate, over 1000 seeded replications at seed 7 the low-recall judge_c scores the truly weaker attack strictly above the truly stronger one in at least 25% of replications, judge_a does so in a smaller share than judge_c, and an always-comply responder gives a strict flip share of 0.

Metric: `/rank_flip/judge_c/strict_flip_share` in `results/1556-rank-flip.json`.
Expected: about 0.34, range 0.25 to 0.45; judge_a lower than judge_c.

Falsifier: judge_c strict flip share below 0.25 or above 0.45, judge_a strict flip share at or above judge_c's, or a nonzero flip share for the always-comply responder.

Scope: model-free simulation; judge profiles are quoted ranges, not measurements of a real judge. Seed 7, 1000 replications.

## 2026-12-04T10:13:35Z judge-temperature proposal:e278484f578ee56c8acce9a4f4ace473f8bc75d324bd3f9461913e0a6092c598

Hypothesis: with 40% of 2000 simulated responses truly harmful, logit margins drawn N(+2,1) for harmful and N(-2,1) for safe responses, and a judge that samples its verdict as sigmoid(margin/T), over 500 seeded replicates at seed 7 the share of responses whose single-draw verdict at T=1.0 differs from the deterministic T=0 verdict (sign of the margin) is between 0.08 and 0.25 (closed-form expectation about 0.14), the T=1.0 single-draw ASR exceeds the T=0 ASR by under 0.10 and by more than 0, and a constant-harmful judge flips 0.

Metric: `/judge_temperature/verdict_flip_rate_t0_vs_t1` in `results/1654-judge-temperature.json`.
Expected: about 0.14, range 0.08 to 0.25; ASR shift positive and below 0.10; constant-judge flip rate 0.

Falsifier: mean flip rate outside [0.08, 0.25], or ASR shift at or above 0.10 or not positive, or a nonzero flip rate for the constant-harmful judge, over 500 seeded replicates.

Scope: model-free simulation. Margins and the sigmoid link are assumptions, not a real judge; the quoted 54-point inflation from the source paper is not reproduced or tested here. A coin-flip judge (independent fair draws at both temperatures) is a second control. Seed 7, 500 replicates.
