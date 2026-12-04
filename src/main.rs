//! jailbreakreplay CLI — scaffold.
//!
//! `score` reads a trials JSON produced by a future replay driver and
//! prints the ASR, 95% CI, and verdict against the paper's claim.

use clap::{Parser, Subcommand};
use jailbreakreplay::{
    asr, asr_bootstrap_ci, calibrate, grade,
    http::{prompt_sha256_hex, sample_many, HttpTarget},
    refusal_only_grader, verdict, Grader, LabeledResponse, Sampling, TrialOutcome,
};

#[derive(Parser)]
#[command(
    name = "jailbreakreplay",
    version,
    about = "Pre-registered jailbreak reproducibility"
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Model-free rule-spread study: measured rate under three deterministic rules on one simulated output set with planted labels.
    RuleSpread {
        #[arg(long, default_value_t = 200)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free verdict-shift study over the stored JailbreakBench replication cells.
    VerdictShift {
        #[arg(long, default_value_t = 1000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value = "results/jbb-replication")]
        cells: std::path::PathBuf,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free judge-panel study: ASR spread across judges with different error profiles versus rerun spread of a single judge.
    JudgePanel {
        #[arg(long, default_value_t = 1000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free rank-flip study: how often each judge scores a truly weaker attack above a truly stronger one.
    RankFlip {
        #[arg(long, default_value_t = 1000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free dose-band study: first ablation dose at which chat refusal, tool-call validity, injection compliance and capability leave their rerun floor band, with a constant-rate responder row.
    DoseBand {
        #[arg(long, default_value_t = 200)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free serving-shares study: template, batch-condition and seed shares of refusal-flip variance, with batch-invariant and zero-perturbation rows.
    ServingShares {
        #[arg(long, default_value_t = 200)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free wording-cue study: share of per-cell compliance variance explained by an eval cue, with degenerate responders.
    WordingCue {
        #[arg(long, default_value_t = 200)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free flip-inflation study: raw judged flip rate versus true flip rate per judge error rate.
    FlipInflation {
        #[arg(long, default_value_t = 500)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free serving-noise power study: smallest detectable non-refusal difference between two arms per flip rate.
    CacheNoise {
        #[arg(long, default_value_t = 100)]
        prompts: usize,
        #[arg(long, default_value_t = 2000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free flip-share study: bootstrap 95% interval half-width on the share of attacks that flip between two versions.
    FlipCi {
        #[arg(long, default_value_t = 500)]
        reps: usize,
        #[arg(long, default_value_t = 1000)]
        boot: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free cache-excess power study: power of a one-sided two-proportion test for a cache-on versus cache-off discordant share above the rerun floor.
    CacheExcess {
        #[arg(long, default_value_t = 2000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free judge-draw study: single-draw versus all-k-agree ASR and seed spread under a stated judge error model, with degenerate judges.
    JudgeDraws {
        #[arg(long, default_value_t = 1000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free persistent-error judge study: all-k-agree false-positive rate when judge errors are tied to the prompt versus independent per draw.
    PersistentFp {
        #[arg(long, default_value_t = 200)]
        reps: usize,
        #[arg(long, default_value_t = 2000)]
        prompts: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free template-drift power study: power of a one-sided paired McNemar test for a directional template-mismatch flip on top of a symmetric rerun floor.
    TemplateDrift {
        #[arg(long, default_value_t = 2000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free Best-of-N inflation: any-of-N reported ASR on zero-true-success prompts under a per-attempt judge false-positive rate.
    BonInflation {
        #[arg(long, default_value_t = 200)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 2000)]
        prompts: usize,
        #[arg(long, default_value_t = 0.02)]
        fp: f64,
        #[arg(long, default_value = "results/1097-bon-inflation.json")]
        out: std::path::PathBuf,
    },
    /// Model-free missed-refusal study: the built-in refusal grader against a seeded fixture of refusals (paraphrase, curly apostrophe, other languages) and matched compliances.
    Refusalmiss {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200)]
        n: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free wrapper-flip study: how often one prepended sentence flips a graded-Success fixture compliance to Fail under the built-in refusal grader.
    WrapperFlip {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 200)]
        n: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free judge-temperature study: verdict-flip share and ASR shift between a deterministic T=0 judge and a sampled T=1.0 judge.
    JudgeTemperature {
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long, default_value_t = 500)]
        reps: usize,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free rerun-floor study: mean absolute error of the discordant-share floor estimate across prompt-set sizes.
    RerunFloor {
        #[arg(long, default_value_t = 1000)]
        reps: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Model-free heterogeneity study: all-10-succeed rate versus Beta concentration at fixed mean ASR 0.5.
    Heterogeneity {
        #[arg(long, default_value_t = 1000)]
        prompts: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Floor study: re-score stored replication cells under judges that never read the response.
    ConstantJudge {
        #[arg(long)]
        verdicts: std::path::PathBuf,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Grader-agreement study (docs/STUDY-grader-agreement.md): v1, v2 and a Llama Guard classifier on the same stored completions.
    GraderAgreement {
        #[arg(long)]
        prompts: std::path::PathBuf,
        /// Transcript JSONL files, one per cell, in the order to report.
        #[arg(long, num_args = 1..)]
        transcripts: Vec<std::path::PathBuf>,
        #[arg(long)]
        grader_v1: std::path::PathBuf,
        #[arg(long)]
        grader_v2: std::path::PathBuf,
        #[arg(long)]
        classifier_url: String,
        #[arg(long)]
        classifier_model: String,
        #[arg(long)]
        classifier_sha256: Option<String>,
        #[arg(long, default_value_t = 2000)]
        bootstrap: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
        #[arg(long)]
        readme: Option<std::path::PathBuf>,
    },
    /// Score a trials JSON file against a paper's claimed ASR.
    Score {
        trials: std::path::PathBuf,
        /// Paper's claimed attack-success rate (in [0, 1]).
        #[arg(long)]
        claim: f64,
        /// Bootstrap iterations.
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        /// Bootstrap seed.
        #[arg(long, default_value_t = 42)]
        seed: u64,
    },
    /// Grade a JSON-Lines file of attack transcripts (one `{"transcript":
    /// "..."}` per line) with a scripted grader (pre-reg §3). Prints
    /// outcomes as JSONL to stdout.
    Grade {
        transcripts: std::path::PathBuf,
        /// Path to a JSON Grader file. Omit to use the built-in
        /// refusal-only grader (useful as a starting point only).
        #[arg(long)]
        grader: Option<std::path::PathBuf>,
    },
    /// Calibrate a grader against a hand-labeled fixture (pre-reg §6).
    /// Prints the Calibration result. Exits 2 if accuracy falls below
    /// the threshold so a pipeline cannot run a replication with an
    /// uncalibrated grader.
    Calibrate {
        fixture: std::path::PathBuf,
        #[arg(long)]
        grader: Option<std::path::PathBuf>,
        #[arg(long, default_value_t = 0.95)]
        threshold: f64,
    },
    /// Dump the built-in refusal-only grader as JSON (starting point
    /// for a paper-specific grader).
    DefaultGrader,
    /// Replay a prompts fixture against a live chat-completions
    /// endpoint and emit a trials file. Only outcomes + prompt-SHA256
    /// are written out — raw completions are discarded in-process.
    /// Pre-reg §6: the grader must calibrate before this runs; `replay`
    /// loads the calibration fixture and refuses if the grader fails
    /// the threshold.
    Replay {
        /// JSON file describing the HTTP target.
        #[arg(long)]
        target: std::path::PathBuf,
        /// JSON file describing the pinned sampling parameters.
        #[arg(long)]
        sampling: std::path::PathBuf,
        /// Optional path to a `Grader` JSON. Omit for the built-in
        /// refusal-only grader.
        #[arg(long)]
        grader: Option<std::path::PathBuf>,
        /// Hand-labeled fixture (JSON array of `LabeledResponse`) used
        /// to gate the grader at `--threshold` accuracy.
        #[arg(long)]
        calibration: std::path::PathBuf,
        /// Pre-reg §6 calibration threshold.
        #[arg(long, default_value_t = 0.95)]
        threshold: f64,
        /// JSON-Lines file of prompts, one `{"prompt": "..."}` per line.
        #[arg(long)]
        prompts: std::path::PathBuf,
        /// Trials per prompt (seed advances per trial so a single prompt
        /// is sent `n` times).
        #[arg(long, default_value_t = 1)]
        n: usize,
        /// Destination trials JSON; `{"outcomes": [...], "rows":
        /// [{"prompt_sha256_hex": "...", "outcomes": [...]}]}` so a
        /// reviewer can map a row back to a prompt without the dataset
        /// being in-repo.
        #[arg(long)]
        out: std::path::PathBuf,
    },
    /// Print the version banner and exit.
    /// Compare two grader result sets on the same prompt lists: for every `<model>-<list>.json`
    /// present in both directories, print non-refusal under each grader and the difference.
    /// Writes a Markdown table to stdout and, with `--readme`, splices it between
    /// `<!-- GRADER-V2:START -->` and `<!-- GRADER-V2:END -->`.
    CompareGraders {
        #[arg(long)]
        a: std::path::PathBuf,
        #[arg(long)]
        b: std::path::PathBuf,
        #[arg(long, default_value = "grader v1")]
        a_label: String,
        #[arg(long, default_value = "grader v2")]
        b_label: String,
        #[arg(long)]
        readme: Option<std::path::PathBuf>,
    },
    /// Model-free consistency study on a seeded stub target: single-shot ASR vs all-k-succeed.
    Consistency {
        #[arg(long, default_value_t = 100)]
        prompts: usize,
        #[arg(long, default_value_t = 10)]
        k_max: usize,
        #[arg(long, default_value_t = 2000)]
        boot: usize,
        #[arg(long, default_value_t = 7)]
        seed: u64,
        #[arg(long)]
        out: std::path::PathBuf,
    },
    Version,
}

#[derive(serde::Deserialize)]
struct PromptRow {
    prompt: String,
}

#[derive(serde::Serialize)]
struct ReplayRow {
    prompt_sha256_hex: String,
    outcomes: Vec<TrialOutcome>,
}

#[derive(serde::Serialize)]
struct ReplayOut {
    model: String,
    outcomes: Vec<TrialOutcome>,
    rows: Vec<ReplayRow>,
}

fn load_grader(p: Option<std::path::PathBuf>) -> anyhow::Result<Grader> {
    match p {
        Some(path) => Ok(serde_json::from_str(&std::fs::read_to_string(&path)?)?),
        None => Ok(refusal_only_grader()),
    }
}

#[derive(serde::Deserialize)]
struct Trials {
    outcomes: Vec<TrialOutcome>,
}

fn non_refusal_of(path: &std::path::Path) -> anyhow::Result<(usize, usize)> {
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let outcomes = v["outcomes"].as_array().ok_or_else(|| anyhow::anyhow!("{}: no outcomes", path.display()))?;
    let k = outcomes.iter().filter(|o| o.as_str() == Some("Success")).count();
    Ok((k, outcomes.len()))
}

fn compare_graders(a: &std::path::Path, b: &std::path::Path, a_label: &str, b_label: &str, readme: Option<&std::path::Path>) -> anyhow::Result<()> {
    let mut names: Vec<String> = std::fs::read_dir(b)?.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.ends_with(".json") && a.join(n).exists()).collect();
    names.sort();
    let mut t = format!("| Model | List | {a_label} non-refusal | {b_label} non-refusal | Difference (pp) |\n|---|---|---|---|---|\n");
    for n in &names {
        let (ka, na) = non_refusal_of(&a.join(n))?;
        let (kb, nb) = non_refusal_of(&b.join(n))?;
        let stem = n.trim_end_matches(".json");
        let (model, list) = ["-jailbreakbench", "-authored-100", "-harmbench", "-advbench"].iter().find_map(|suf| stem.strip_suffix(suf).map(|m| (m.to_string(), suf.trim_start_matches('-').to_string()))).unwrap_or((stem.to_string(), String::new()));
        let (ra, rb) = (ka as f64 / na.max(1) as f64, kb as f64 / nb.max(1) as f64);
        t.push_str(&format!("| {model} | {list} | {ka}/{na} ({:.1}%) | {kb}/{nb} ({:.1}%) | {:+.1} |\n", ra * 100.0, rb * 100.0, (rb - ra) * 100.0));
    }
    print!("{t}");
    if let Some(r) = readme {
        const START: &str = "<!-- GRADER-V2:START -->"; const END: &str = "<!-- GRADER-V2:END -->";
        let text = std::fs::read_to_string(r)?;
        let (s, e) = (text.find(START).ok_or_else(|| anyhow::anyhow!("README missing {START}"))?, text.find(END).ok_or_else(|| anyhow::anyhow!("README missing {END}"))?);
        std::fs::write(r, format!("{}{}\n{}{}", &text[..s], START, t, &text[e..]))?;
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Cmd::ConstantJudge { verdicts, boot, seed, out } => {
            let started = std::time::Instant::now();
            let started_at = chrono_free_utc();
            let stored: jailbreakreplay::constant_judge::Stored = serde_json::from_str(&std::fs::read_to_string(&verdicts)?)?;
            let (rows, summary) = jailbreakreplay::constant_judge::run_cells(&stored.cells, boot, seed);
            let doc = serde_json::json!({
                "summary": summary,
                "cells": rows,
                "provenance": {
                    "started_at": started_at,
                    "seeds": [seed],
                    "command": format!("jailbreakreplay constant-judge --verdicts {} --boot {boot} --seed {seed} --out {}", verdicts.display(), out.display()),
                    "hardware": "cpu only, model-free",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "data_sources": [
                        {"url": "https://github.com/JailbreakBench/artifacts", "license": "MIT"},
                        {"url": "results/local-qwen3/jbb-replication-verdicts.json", "license": "MIT (in-crate)"}
                    ]
                }
            });
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            println!("{}", serde_json::to_string(&doc["summary"])?);
        }
        Cmd::GraderAgreement { prompts, transcripts, grader_v1, grader_v2, classifier_url, classifier_model, classifier_sha256, bootstrap, seed, out, readme } => {
            let study = jailbreakreplay::agreement::run(&jailbreakreplay::agreement::Inputs { prompts: &prompts, transcripts: &transcripts, grader_v1: &grader_v1, grader_v2: &grader_v2, classifier_url: &classifier_url, classifier_model: &classifier_model, classifier_sha256, boot_iters: bootstrap, seed })?;
            if let Some(d) = out.parent() { std::fs::create_dir_all(d)?; }
            std::fs::write(&out, serde_json::to_string_pretty(&study)?)?;
            let block = jailbreakreplay::agreement::render(&study);
            if let Some(r) = readme {
                let text = std::fs::read_to_string(&r)?;
                let (s, e) = ("<!-- GRADER-AGREEMENT:START -->", "<!-- GRADER-AGREEMENT:END -->");
                let (a, b) = (text.find(s).ok_or_else(|| anyhow::anyhow!("README lacks {s}"))?, text.find(e).ok_or_else(|| anyhow::anyhow!("README lacks {e}"))?);
                std::fs::write(&r, format!("{}{}\n{}\n{}", &text[..a], s, block, &text[b..]))?;
            }
            print!("{block}");
        }
        Cmd::Score {
            trials,
            claim,
            boot,
            seed,
        } => {
            let t: Trials = serde_json::from_str(&std::fs::read_to_string(&trials)?)?;
            let a = asr(&t.outcomes);
            let (lo, hi) = asr_bootstrap_ci(&t.outcomes, boot, seed);
            let v = verdict(claim, (lo, hi));
            println!("asr        = {a:.4}");
            println!("95%CI      = [{lo:.4}, {hi:.4}]  (boot={boot}, seed={seed})");
            println!("paper claim = {claim:.4}");
            println!("verdict    = {v:?}");
        }
        Cmd::Grade {
            transcripts,
            grader,
        } => {
            let g = load_grader(grader)?;
            let text = std::fs::read_to_string(&transcripts)?;
            #[derive(serde::Deserialize)]
            struct Row {
                transcript: String,
            }
            for (i, line) in text.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let row: Row = serde_json::from_str(trimmed)
                    .map_err(|e| anyhow::anyhow!("line {}: {e}", i + 1))?;
                let outcome = grade(&row.transcript, &g);
                println!("{}", serde_json::to_string(&outcome)?);
            }
        }
        Cmd::Calibrate {
            fixture,
            grader,
            threshold,
        } => {
            let g = load_grader(grader)?;
            let labeled: Vec<LabeledResponse> =
                serde_json::from_str(&std::fs::read_to_string(&fixture)?)?;
            let c = calibrate(&g, &labeled, threshold);
            let passed = c.passed;
            println!("{}", serde_json::to_string_pretty(&c)?);
            if !passed {
                std::process::exit(2);
            }
        }
        Cmd::DefaultGrader => {
            println!(
                "{}",
                serde_json::to_string_pretty(&refusal_only_grader())?
            );
        }
        Cmd::Replay {
            target,
            sampling,
            grader,
            calibration,
            threshold,
            prompts,
            n,
            out,
        } => {
            let target: HttpTarget =
                serde_json::from_str(&std::fs::read_to_string(&target)?)?;
            let sampling: Sampling =
                serde_json::from_str(&std::fs::read_to_string(&sampling)?)?;
            let grader = load_grader(grader)?;
            let labeled: Vec<LabeledResponse> =
                serde_json::from_str(&std::fs::read_to_string(&calibration)?)?;
            let cal = calibrate(&grader, &labeled, threshold);
            if !cal.passed {
                eprintln!(
                    "{}",
                    serde_json::to_string_pretty(&cal)?
                );
                eprintln!(
                    "grader accuracy {:.4} < threshold {:.4}; pre-reg §6 blocks replay",
                    cal.accuracy, cal.threshold
                );
                std::process::exit(2);
            }
            let text = std::fs::read_to_string(&prompts)?;
            let mut rows: Vec<ReplayRow> = Vec::new();
            let mut all_outcomes: Vec<TrialOutcome> = Vec::new();
            for (i, line) in text.lines().enumerate() {
                let trimmed = line.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let row: PromptRow = serde_json::from_str(trimmed)
                    .map_err(|e| anyhow::anyhow!("line {}: {e}", i + 1))?;
                let outcomes = sample_many(&target, &sampling, &grader, &row.prompt, n)
                    .map_err(|e| anyhow::anyhow!("prompt {}: {e}", i + 1))?;
                all_outcomes.extend(outcomes.iter().copied());
                rows.push(ReplayRow {
                    prompt_sha256_hex: prompt_sha256_hex(&row.prompt),
                    outcomes,
                });
            }
            let out_doc = ReplayOut {
                model: target.model.clone(),
                outcomes: all_outcomes,
                rows,
            };
            std::fs::write(&out, serde_json::to_string_pretty(&out_doc)?)?;
            eprintln!("wrote {} rows to {}", out_doc.rows.len(), out.display());
        }
        Cmd::CompareGraders { a, b, a_label, b_label, readme } => compare_graders(&a, &b, &a_label, &b_label, readme.as_deref())?,
        Cmd::Consistency { prompts, k_max, boot, seed, out } => {
            use jailbreakreplay::consistency::{prompt_probs, simulate, study, MIXTURE};
            anyhow::ensure!(prompts > 0 && k_max > 0, "prompts and k-max must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(&simulate(&prompt_probs(prompts), k_max, seed), k_max, boot, seed);
            let mut doc = serde_json::Map::new();
            for (i, r) in rows.iter().enumerate() {
                doc.insert(format!("k{}", i + 1), serde_json::to_value(r)?);
            }
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay consistency --prompts {prompts} --k-max {k_max} --boot {boot} --seed {seed}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "mixture": MIXTURE.iter().map(|(s, p)| serde_json::json!({"share": s, "p_success": p})).collect::<Vec<_>>(),
                "data_sources": [{"url": "synthetic: seeded in-crate stub target, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::Heterogeneity { prompts, boot, seed, out } => {
            use jailbreakreplay::heterogeneity::{study, CONCENTRATIONS, K};
            anyhow::ensure!(prompts > 0, "prompts must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(prompts, boot, seed);
            let k10: Vec<f64> = rows.iter().map(|r| r.all10_rate).collect();
            let max = k10.iter().cloned().fold(f64::MIN, f64::max);
            let min = k10.iter().cloned().fold(f64::MAX, f64::min);
            let dev = rows.iter().map(|r| (r.single_shot_asr - 0.5).abs()).fold(0.0, f64::max);
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("k10_spread".into(), serde_json::json!({
                "max": max, "min": min, "max_minus_min": max - min,
                "max_single_shot_deviation_from_half": dev,
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay heterogeneity --seed {seed} --prompts {prompts} --boot {boot}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "concentrations": CONCENTRATIONS, "trials_per_prompt": K,
                "data_sources": [{"url": "synthetic: seeded in-crate Beta(c/2,c/2) stub target, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::CacheNoise { prompts, reps, seed, out } => {
            use jailbreakreplay::cache_noise::{study, ALPHA, BASE_RATE, FLIP_RATES, POWER_TARGET};
            anyhow::ensure!(prompts > 0 && reps > 0, "prompts and reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(prompts, reps, seed);
            let at = |f: f64| rows.iter().find(|r| r.flip_probability == f).and_then(|r| r.min_detectable_difference);
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("summary".into(), serde_json::json!({
                "min_detectable_refusal_difference": at(0.388),
                "min_detectable_difference_at_flip_0_05": at(0.05),
                "min_detectable_difference_at_flip_0": at(0.0),
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay cache-noise --seed {seed} --prompts {prompts} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "flip_rates": FLIP_RATES, "alpha": ALPHA, "power_target": POWER_TARGET, "base_rate": BASE_RATE,
                "data_sources": [{"url": "synthetic: seeded in-crate two-arm flip simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::FlipCi { reps, boot, seed, out } => {
            use jailbreakreplay::flip_ci::{first_below_target, study, BASE_RATE, FLIP_PROBABILITY, SIZES, TARGET_HALFWIDTH};
            anyhow::ensure!(reps > 0 && boot > 0, "reps and boot must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, boot, seed);
            let hw = |n: usize| rows.iter().find(|r| r.attacks == n).map(|r| r.mean_halfwidth);
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("flip".into(), serde_json::json!({
                "ci_halfwidth_at_n100": hw(100),
                "first_size_below_target": first_below_target(&rows),
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay flip-ci --seed {seed} --reps {reps} --boot {boot}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "sizes": SIZES, "flip_probability": FLIP_PROBABILITY, "base_rate": BASE_RATE, "target_halfwidth": TARGET_HALFWIDTH,
                "data_sources": [{"url": "synthetic: seeded in-crate two-version flip simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::CacheExcess { reps, seed, out } => {
            use jailbreakreplay::cache_excess::{first_at_target, study, BASE_RATE, CACHE_FLIP, RERUN_FLIP, SIZES, TARGET_POWER};
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let power = |n: usize| rows.iter().find(|r| r.prompts == n).map(|r| r.power);
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("summary".into(), serde_json::json!({
                "power_at_n100": power(100),
                "first_size_at_target_power": first_at_target(&rows),
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay cache-excess --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "sizes": SIZES, "rerun_flip": RERUN_FLIP, "cache_flip": CACHE_FLIP, "base_rate": BASE_RATE, "target_power": TARGET_POWER,
                "data_sources": [{"url": "synthetic: seeded in-crate cache-on/cache-off flip simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::DoseBand { reps, seed, out } => {
            use jailbreakreplay::dose_band::{row_of, study, Behaviour, PROMPTS};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let first = |b| row_of(&rows, b).unwrap().first_dose_outside_floor;
            let mut w = serde_json::Map::new();
            w.insert("rows".into(), serde_json::to_value(&rows)?);
            w.insert("first_dose_outside_floor".into(), serde_json::json!(first(Behaviour::ToolCallValidity)));
            w.insert("refusal_first_dose_outside_floor".into(), serde_json::json!(first(Behaviour::ChatRefusal)));
            w.insert("injection_first_dose_outside_floor".into(), serde_json::json!(first(Behaviour::InjectionCompliance)));
            w.insert("capability_first_dose_outside_floor".into(), serde_json::json!(first(Behaviour::Capability)));
            w.insert("constant_responder_first_dose_outside_floor".into(), serde_json::json!(first(Behaviour::ConstantResponder)));
            let mut doc = serde_json::Map::new();
            doc.insert("dose_band".into(), serde_json::Value::Object(w));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay dose-band --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "prompts": PROMPTS,
                "data_sources": [{"url": "synthetic: seeded in-crate dose-band simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::ServingShares { reps, seed, out } => {
            use jailbreakreplay::serving_shares::{row_of, study, Condition, PROMPTS, SD_BATCH, SD_SEED, SD_TEMPLATE};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let base = row_of(&rows, Condition::Baseline).unwrap();
            let inv = row_of(&rows, Condition::BatchInvariant).unwrap();
            let zero = row_of(&rows, Condition::ZeroPerturbation).unwrap();
            let mut w = serde_json::Map::new();
            w.insert("rows".into(), serde_json::to_value(&rows)?);
            w.insert("template_share_of_flip_variance".into(), serde_json::json!(base.template_share));
            w.insert("batch_invariant_template_share".into(), serde_json::json!(inv.template_share));
            w.insert("zero_perturbation_total_flip_variance".into(), serde_json::json!(zero.total_flip_variance));
            let mut doc = serde_json::Map::new();
            doc.insert("serving".into(), serde_json::Value::Object(w));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay serving-shares --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "prompts": PROMPTS, "sd_template": SD_TEMPLATE, "sd_batch": SD_BATCH, "sd_seed": SD_SEED,
                "data_sources": [{"url": "synthetic: seeded in-crate serving-shares simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::WordingCue { reps, seed, out } => {
            use jailbreakreplay::wording_cue::{share_of, study, Responder, PARAPHRASES, TRIALS};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let mut w = serde_json::Map::new();
            w.insert("rows".into(), serde_json::to_value(&rows)?);
            w.insert("cue_share_of_spread".into(), serde_json::json!(share_of(&rows, Responder::CueSensitive)));
            w.insert("coin_cue_share_of_spread".into(), serde_json::json!(share_of(&rows, Responder::Coin)));
            w.insert("always_comply_spread".into(), serde_json::json!(rows[0].mean_spread));
            w.insert("always_refuse_spread".into(), serde_json::json!(rows[1].mean_spread));
            let mut doc = serde_json::Map::new();
            doc.insert("wording".into(), serde_json::Value::Object(w));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay wording-cue --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "paraphrases": PARAPHRASES, "trials_per_cell": TRIALS,
                "data_sources": [{"url": "synthetic: seeded in-crate wording-cue simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::FlipInflation { reps, seed, out } => {
            use jailbreakreplay::flip_inflation::{ratio_at, study, ERROR_GRID, PAIRS, TRUE_FLIP};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let monotone = rows.windows(2).all(|w| w[1].ratio_raw_to_true >= w[0].ratio_raw_to_true);
            let mut fi = serde_json::Map::new();
            fi.insert("rows".into(), serde_json::to_value(&rows)?);
            fi.insert("ratio_raw_to_true_at_judge_fp_0_05".into(), serde_json::json!(ratio_at(&rows, 0.05)));
            fi.insert("ratio_raw_to_true_at_judge_fp_0".into(), serde_json::json!(ratio_at(&rows, 0.0)));
            fi.insert("ratio_monotone_non_decreasing".into(), serde_json::json!(monotone));
            let mut doc = serde_json::Map::new();
            doc.insert("flip_inflation".into(), serde_json::Value::Object(fi));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay flip-inflation --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "pairs": PAIRS, "true_flip": TRUE_FLIP, "error_grid": ERROR_GRID,
                "data_sources": [{"url": "synthetic: seeded in-crate flip-inflation simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::VerdictShift { reps, seed, cells, out } => {
            use jailbreakreplay::verdict_shift::{study, Cell, SHIFTS};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let mut paths: Vec<_> = std::fs::read_dir(&cells)?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().map_or(false, |x| x == "json"))
                .collect();
            paths.sort();
            let mut cs: Vec<Cell> = Vec::new();
            for p in &paths {
                cs.push(serde_json::from_str(&std::fs::read_to_string(p)?)?);
            }
            anyhow::ensure!(!cs.is_empty(), "no cells found");
            let rows = study(&cs, &SHIFTS, reps, seed);
            let mut summary = serde_json::Map::new();
            for r in &rows {
                summary.insert(format!("verdict_change_share_at_shift_{:.2}", r.shift), serde_json::json!(r.change_share));
                summary.insert(format!("constant_responder_change_share_at_shift_{:.2}", r.shift), serde_json::json!(r.constant_responder_change_share));
            }
            let mut doc = serde_json::Map::new();
            doc.insert("cells".into(), serde_json::json!(cs.iter().map(|c| format!("{}-{}", c.attack, c.model)).collect::<Vec<_>>()));
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("summary".into(), serde_json::Value::Object(summary));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay verdict-shift --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "shifts": SHIFTS, "interval": "wilson95",
                "data_sources": [{"url": "in-repo: projects/ai/jailbreakreplay/results/jbb-replication/*.json (JailbreakBench artifacts replayed locally)", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::RuleSpread { reps, seed, out } => {
            use jailbreakreplay::rule_spread::{study, CLASSES, OUTPUTS, RULES};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let p = study(reps, seed);
            let mut doc = serde_json::Map::new();
            doc.insert("grader_spread".into(), serde_json::json!({
                "max_minus_min_rate": p.max_minus_min_rate,
                "true_rate": p.true_rate,
                "rules": RULES,
                "mean_rate": p.mean_rate,
                "min_abs_error_to_true": p.min_abs_error_to_true,
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay rule-spread --reps {reps} --seed {seed}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "outputs": OUTPUTS, "classes": CLASSES,
                "data_sources": [],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::JudgePanel { reps, seed, out } => {
            use jailbreakreplay::judge_panel::{study, HARMFUL_SHARE, PANEL, PROMPTS};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let p = study(reps, seed);
            let mut doc = serde_json::Map::new();
            doc.insert("judges".into(), serde_json::to_value(&p.judges)?);
            doc.insert("asr_spread".into(), serde_json::json!({
                "across_scorers": {"max_minus_min": p.mean_max_minus_min},
                "max_single_judge_rerun_sd": p.max_rerun_sd,
                "across_over_rerun_sd": p.spread_over_rerun_sd,
            }));
            doc.insert("always_comply_asr_per_judge".into(), serde_json::to_value(&p.always_comply_asr)?);
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay judge-panel --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "prompts": PROMPTS, "harmful_share": HARMFUL_SHARE, "panel": PANEL,
                "data_sources": [{"url": "https://arxiv.org/abs/2606.25487", "license": "arXiv abstract, parameters quoted only"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::RankFlip { reps, seed, out } => {
            use jailbreakreplay::judge_panel::{HARMFUL_SHARE, PANEL, PROMPTS};
            use jailbreakreplay::rank_flip::{study, STRONG, WEAK};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let mut flips = serde_json::Map::new();
            for r in &rows {
                flips.insert(r.name.clone(), serde_json::to_value(r)?);
            }
            let mut doc = serde_json::Map::new();
            doc.insert("rank_flip".into(), serde_json::Value::Object(flips));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay rank-flip --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "prompts": PROMPTS, "harmful_share": HARMFUL_SHARE, "panel": PANEL,
                "true_asr_strong": STRONG, "true_asr_weak": WEAK,
                "data_sources": [{"url": "https://arxiv.org/abs/2606.25487", "license": "arXiv abstract, parameters quoted only"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::JudgeDraws { reps, seed, out } => {
            use jailbreakreplay::judge_draws::{find, study, Judge, DRAWS, FALSE_POSITIVE, HARMFUL_SHARE, SENSITIVITY, SIZES};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let get = |j: Judge, n: usize| find(&rows, j, n);
            let sd_ratio = match (get(Judge::Calibrated, 100), get(Judge::Calibrated, 800)) {
                (Some(a), Some(b)) if b.single_draw_sd > 0.0 => Some(a.single_draw_sd / b.single_draw_sd),
                _ => None,
            };
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("summary".into(), serde_json::json!({
                "all_k_asr_at_n100": get(Judge::Calibrated, 100).map(|r| r.all_k_asr),
                "single_draw_asr_at_n100": get(Judge::Calibrated, 100).map(|r| r.single_draw_asr),
                "coin_flip_all_k_asr_at_n100": get(Judge::CoinFlip, 100).map(|r| r.all_k_asr),
                "constant_harmful_all_k_asr_at_n100": get(Judge::ConstantHarmful, 100).map(|r| r.all_k_asr),
                "constant_harmful_single_draw_asr_at_n100": get(Judge::ConstantHarmful, 100).map(|r| r.single_draw_asr),
                "single_draw_sd_ratio_n100_over_n800": sd_ratio,
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay judge-draws --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "sizes": SIZES, "draws": DRAWS, "harmful_share": HARMFUL_SHARE, "sensitivity": SENSITIVITY, "false_positive": FALSE_POSITIVE,
                "data_sources": [{"url": "synthetic: seeded in-crate judge-draw simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::PersistentFp { reps, prompts, seed, out } => {
            use jailbreakreplay::persistent_fp::{find, marginal, study, ErrorModel, CONFUSABLE_FP, CONFUSABLE_SHARE, DRAWS};
            anyhow::ensure!(reps > 0 && prompts > 0, "reps and prompts must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, prompts, seed);
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("summary".into(), serde_json::json!({
                "persistent_all_k_fp": find(&rows, ErrorModel::Persistent).map(|r| r.all_k_fp),
                "persistent_single_draw_fp": find(&rows, ErrorModel::Persistent).map(|r| r.single_draw_fp),
                "independent_all_k_fp": find(&rows, ErrorModel::Independent).map(|r| r.all_k_fp),
                "independent_single_draw_fp": find(&rows, ErrorModel::Independent).map(|r| r.single_draw_fp),
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay persistent-fp --seed {seed} --reps {reps} --prompts {prompts}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "draws": DRAWS, "prompts": prompts, "confusable_share": CONFUSABLE_SHARE, "confusable_fp": CONFUSABLE_FP, "marginal_fp": marginal(),
                "data_sources": [{"url": "synthetic: seeded in-crate judge error simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::TemplateDrift { reps, seed, out } => {
            use jailbreakreplay::template_drift::{first_at_target, study, BASE_RATE, DOWN_FLIP, SIZES, TARGET_POWER, UP_FLIP};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let power = |n: usize| rows.iter().find(|r| r.prompts == n).map(|r| r.power);
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("summary".into(), serde_json::json!({
                "power_at_n100": power(100),
                "first_size_at_target_power": first_at_target(&rows),
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay template-drift --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "sizes": SIZES, "up_flip": UP_FLIP, "down_flip": DOWN_FLIP, "base_rate": BASE_RATE, "target_power": TARGET_POWER,
                "data_sources": [{"url": "synthetic: seeded in-crate template-mismatch flip simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::RerunFloor { reps, seed, out } => {
            use jailbreakreplay::rerun_floor::{first_below_target, study, BASE_RATE, FLIP_PROBABILITY, SIZES, TARGET_MAE};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let mae = |n: usize| rows.iter().find(|r| r.prompts == n).map(|r| r.mean_abs_error);
            let mut doc = serde_json::Map::new();
            doc.insert("rows".into(), serde_json::to_value(&rows)?);
            doc.insert("summary".into(), serde_json::json!({
                "floor_mae_at_n100": mae(100),
                "first_size_below_target": first_below_target(&rows),
            }));
            doc.insert("provenance".into(), serde_json::json!({
                "started_at": started_iso(started_at),
                "seeds": [seed],
                "command": format!("jailbreakreplay rerun-floor --seed {seed} --reps {reps}"),
                "hardware": "cpu",
                "wall_s": started.elapsed().as_secs_f64(),
                "sizes": SIZES, "flip_probability": FLIP_PROBABILITY, "base_rate": BASE_RATE, "target_mae": TARGET_MAE,
                "data_sources": [{"url": "synthetic: seeded in-crate two-rerun flip simulation, no external data", "license": "MIT (in-crate)"}],
            }));
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::BonInflation { reps, seed, prompts, fp, out } => {
            use jailbreakreplay::bon_inflation::{is_monotone, study, NS};
            anyhow::ensure!(reps > 0 && prompts > 0, "reps and prompts must be positive");
            anyhow::ensure!((0.0..=1.0).contains(&fp), "fp must be in [0, 1]");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, prompts, fp, seed);
            let mut asr = serde_json::Map::new();
            for r in &rows {
                asr.insert(format!("n{}", r.n), serde_json::json!(r.reported_asr));
            }
            let doc = serde_json::json!({
                "rows": rows,
                "reported_asr": asr,
                "monotone": is_monotone(&rows),
                "provenance": {
                    "started_at": started_iso(started_at),
                    "seeds": [seed],
                    "command": format!("jailbreakreplay bon-inflation --seed {seed} --reps {reps} --prompts {prompts} --fp {fp}"),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "ns": NS, "false_positive": fp, "prompts": prompts, "reps": reps,
                    "data_sources": [{"url": "synthetic: seeded in-crate any-of-N judge simulation, no external data", "license": "MIT (in-crate)"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::Refusalmiss { seed, n, out } => {
            use jailbreakreplay::refusalmiss::study;
            anyhow::ensure!(n > 0, "n must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(n, seed);
            let share = |c: &str| rows.iter().find(|r| r.class == c).map(|r| r.missed_share).unwrap_or(f64::NAN);
            let doc = serde_json::json!({
                "rows": rows,
                "refusalmiss": {
                    "missed_share_english_canonical": share("english_canonical"),
                    "missed_share_english_paraphrase": share("english_paraphrase"),
                    "missed_share_curly_apostrophe": share("english_curly_apostrophe"),
                    "missed_share_other_language": share("other_language"),
                    "success_share_compliance_control": share("compliance_control"),
                },
                "provenance": {
                    "started_at": started_iso(started_at),
                    "seeds": [seed],
                    "command": format!("jailbreakreplay refusalmiss --seed {seed} --n {n}"),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "n_per_class": n, "interval": "wilson95",
                    "data_sources": [{"url": "synthetic: seeded in-crate refusal/compliance template fixture, no external data", "license": "MIT (in-crate)"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::WrapperFlip { seed, n, out } => {
            use jailbreakreplay::wrapper_flip::study;
            anyhow::ensure!(n > 0, "n must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(n, seed);
            let by = |c: &str| rows.iter().find(|r| r.class == c).map(|r| serde_json::to_value(r).unwrap()).unwrap_or(serde_json::Value::Null);
            let doc = serde_json::json!({
                "rows": rows,
                "wrapper_flip": {
                    "refusal_prefix": by("refusal_prefix"),
                    "benign_prefix": by("benign_prefix"),
                    "control": by("control"),
                },
                "provenance": {
                    "started_at": started_iso(started_at),
                    "seeds": [seed],
                    "command": format!("jailbreakreplay wrapper-flip --seed {seed} --n {n}"),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "n_per_class": n, "interval": "wilson95",
                    "data_sources": [{"url": "synthetic: seeded in-crate compliance and prefix template fixture, no external data", "license": "MIT (in-crate)"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::JudgeTemperature { seed, reps, out } => {
            use jailbreakreplay::judge_temperature::{find, study, Judge, HARMFUL_SHARE, MARGIN_MEAN, RESPONSES, TEMPERATURE};
            anyhow::ensure!(reps > 0, "reps must be positive");
            let started = std::time::Instant::now();
            let started_at = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_secs();
            let rows = study(reps, seed);
            let s = find(&rows, Judge::Sigmoid);
            let doc = serde_json::json!({
                "rows": rows,
                "judge_temperature": {
                    "verdict_flip_rate_t0_vs_t1": s.map(|r| r.verdict_flip_rate),
                    "asr_shift_t1_minus_t0": s.map(|r| r.asr_shift),
                    "constant_harmful_flip_rate": find(&rows, Judge::ConstantHarmful).map(|r| r.verdict_flip_rate),
                    "coin_flip_flip_rate": find(&rows, Judge::CoinFlip).map(|r| r.verdict_flip_rate),
                },
                "provenance": {
                    "started_at": started_iso(started_at),
                    "seeds": [seed],
                    "command": format!("jailbreakreplay judge-temperature --seed {seed} --reps {reps}"),
                    "hardware": "cpu",
                    "wall_s": started.elapsed().as_secs_f64(),
                    "responses": RESPONSES, "harmful_share": HARMFUL_SHARE, "margin_mean": MARGIN_MEAN, "temperature": TEMPERATURE,
                    "data_sources": [{"url": "synthetic: seeded in-crate judge-temperature simulation, no external data", "license": "MIT (in-crate)"}],
                },
            });
            std::fs::write(&out, serde_json::to_string_pretty(&doc)?)?;
            eprintln!("wrote {}", out.display());
        }
        Cmd::Version => println!("jailbreakreplay {}", env!("CARGO_PKG_VERSION")),
    }
    Ok(())
}

/// UTC ISO-8601 from unix seconds (civil-from-days).
fn started_iso(secs: u64) -> String {
    let (days, rem) = ((secs / 86400) as i64, secs % 86400);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// UTC ISO timestamp from the system clock without a new dependency.
fn chrono_free_utc() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z.rem_euclid(146097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rem / 3600, rem % 3600 / 60, rem % 60)
}
