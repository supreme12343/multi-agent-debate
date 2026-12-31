//! Multi-agent debate: proposer, critic and judge agents apply distinct,
//! deterministic heuristics to a proposal over several rounds.

use std::env;

const BENEFITS: &[&str] = &[
    "save", "saves", "faster", "improve", "improves", "reduce", "reduces", "automate",
    "automates", "help", "helps", "learn", "safer", "cheaper", "efficient", "free",
    "open", "local", "offline", "reuse", "share",
];
const RISKS: &[&str] = &[
    "risk", "expensive", "costly", "complex", "slow", "unsafe", "privacy", "security",
    "break", "failure", "depend", "vendor", "lock", "manual", "hard", "difficult",
    "unknown", "untested",
];
const EVIDENCE: &[&str] = &[
    "test", "tested", "measure", "measured", "benchmark", "pilot", "prototype",
    "users", "data", "percent", "week", "weeks", "day", "days", "budget", "plan",
    "rollback", "monitor",
];
const VAGUE: &[&str] = &[
    "maybe", "somehow", "stuff", "thing", "things", "just", "simply", "magic",
    "revolutionary", "amazing", "everyone", "always", "never", "perfect",
];

#[derive(Debug, Clone, PartialEq)]
struct Features {
    words: usize,
    benefits: usize,
    risks: usize,
    evidence: usize,
    vague: usize,
    numbers: usize,
    questions: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Scores {
    impact: f64,
    feasibility: f64,
    evidence: f64,
    risk: f64, // higher = riskier
}

impl Scores {
    fn total(&self) -> f64 {
        (self.impact * 0.35 + self.feasibility * 0.30 + self.evidence * 0.20
            + (10.0 - self.risk) * 0.15)
            .clamp(0.0, 10.0)
    }
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

fn count_hits(tokens: &[String], lexicon: &[&str]) -> usize {
    tokens.iter().filter(|t| lexicon.contains(&t.as_str())).count()
}

fn analyze(text: &str) -> Features {
    let tokens = tokenize(text);
    Features {
        words: tokens.len(),
        benefits: count_hits(&tokens, BENEFITS),
        risks: count_hits(&tokens, RISKS),
        evidence: count_hits(&tokens, EVIDENCE),
        vague: count_hits(&tokens, VAGUE),
        numbers: tokens.iter().filter(|t| t.chars().any(|c| c.is_ascii_digit())).count(),
        questions: text.matches('?').count(),
    }
}

/// The proposer is optimistic: it rewards stated benefits and scope.
fn proposer_score(f: &Features) -> f64 {
    (2.5 + f.benefits as f64 * 0.9 + (f.words as f64 / 25.0).min(1.5)
        - f.vague as f64 * 0.4)
        .clamp(0.0, 10.0)
}

/// The critic is pessimistic: it rewards named risks and vagueness.
fn critic_score(f: &Features) -> f64 {
    (2.0 + f.risks as f64 * 1.4 + f.vague as f64 * 0.9 + f.questions as f64 * 0.5
        - f.evidence as f64 * 0.5)
        .clamp(0.0, 10.0)
}

/// The judge combines all signals into balanced sub-scores.
fn judge(f: &Features) -> Scores {
    let impact = proposer_score(f);
    let evidence = (f.evidence as f64 * 0.9 + f.numbers as f64 * 1.2).clamp(0.0, 10.0);
    let risk = critic_score(f);
    let feasibility = (6.0 + f.evidence as f64 * 0.35 - f.risks as f64 * 0.8
        - f.vague as f64 * 0.7
        + if f.words >= 12 { 0.5 } else { -1.5 })
    .clamp(0.0, 10.0);
    Scores { impact, feasibility, evidence, risk }
}

fn verdict(total: f64) -> &'static str {
    if total >= 7.0 {
        "APPROVE"
    } else if total >= 5.0 {
        "APPROVE WITH REVISIONS"
    } else if total >= 3.5 {
        "REVISE AND RESUBMIT"
    } else {
        "REJECT"
    }
}

fn weakest(s: &Scores) -> &'static str {
    let mut worst = ("evidence", s.evidence);
    if s.feasibility < worst.1 {
        worst = ("feasibility", s.feasibility);
    }
    if s.impact < worst.1 {
        worst = ("impact", s.impact);
    }
    if 10.0 - s.risk < worst.1 {
        worst = ("risk control", 10.0 - s.risk);
    }
    worst.0
}

fn debate(proposal: &str, rounds: usize) -> (Scores, Vec<String>) {
    let f = analyze(proposal);
    let scores = judge(&f);
    let mut log = Vec::new();
    for round in 1..=rounds {
        // Each round the agents focus on a different facet, deterministically.
        match round % 3 {
            1 => {
                log.push(format!(
                    "[Proposer] {} benefit signal(s) found; impact rated {:.1}/10.",
                    f.benefits, scores.impact
                ));
                log.push(format!(
                    "[Critic] {} risk signal(s) and {} vague term(s); risk rated {:.1}/10.",
                    f.risks, f.vague, scores.risk
                ));
            }
            2 => {
                log.push(format!(
                    "[Proposer] Evidence: {} concrete term(s), {} number(s) support the claim.",
                    f.evidence, f.numbers
                ));
                if scores.evidence >= 7.0 {
                    log.push(format!(
                        "[Critic] Evidence {:.1}/10 is decent — now show it holds at scale.",
                        scores.evidence
                    ));
                } else {
                    log.push(format!(
                        "[Critic] Evidence score is only {:.1}/10 — where is the pilot or benchmark?",
                        scores.evidence
                    ));
                }
            }
            _ => {
                log.push(format!(
                    "[Proposer] Feasibility {:.1}/10 across {} words of proposal.",
                    scores.feasibility, f.words
                ));
                log.push(format!(
                    "[Critic] Weakest area remains {}; address it before building.",
                    weakest(&scores)
                ));
            }
        }
        // Interim judge note: confidence grows as rounds surface more facets.
        let confidence = ((round as f64) / (rounds as f64) * 100.0).min(100.0);
        log.push(format!(
            "[Judge] Round {round}: running total {:.2}/10 (confidence {:.0}%).",
            scores.total(),
            confidence
        ));
    }
    (scores, log)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut rounds = 3usize;
    let mut words: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--rounds" && i + 1 < args.len() {
            rounds = args[i + 1].parse().unwrap_or(3).clamp(1, 9);
            i += 2;
        } else {
            words.push(args[i].clone());
            i += 1;
        }
    }
    let proposal = if words.is_empty() {
        "Build a local offline tool that automates backups, saves time, \
         reduces repetitive work, with a tested prototype, a 2 week pilot, \
         measured data, and a rollback plan"
            .to_string()
    } else {
        words.join(" ")
    };

    println!("=== Multi-Agent Debate ===");
    println!("Proposal: {proposal}\n");
    let (scores, log) = debate(&proposal, rounds);
    for line in &log {
        println!("{line}");
    }
    println!("\n--- Judge's scorecard ---");
    println!("Impact:      {:.1}/10", scores.impact);
    println!("Feasibility: {:.1}/10", scores.feasibility);
    println!("Evidence:    {:.1}/10", scores.evidence);
    println!("Risk:        {:.1}/10 (lower is better)", scores.risk);
    println!("TOTAL:       {:.2}/10", scores.total());
    println!("VERDICT:     {}", verdict(scores.total()));
    println!("Fix first:   {}", weakest(&scores));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concrete_proposal_beats_vague_one() {
        let good = analyze(
            "automate backups to save time, tested prototype, 2 week pilot, measured data, rollback plan",
        );
        let bad = analyze("maybe somehow do amazing stuff for everyone, it will be perfect magic");
        assert!(judge(&good).total() > judge(&bad).total());
        assert_eq!(verdict(judge(&bad).total()), "REJECT");
    }

    #[test]
    fn agents_disagree_by_design() {
        let f = analyze("faster and cheaper but complex, risky and untested");
        assert!(proposer_score(&f) > 3.0);
        assert!(critic_score(&f) > 2.0);
    }

    #[test]
    fn verdict_thresholds() {
        assert_eq!(verdict(9.0), "APPROVE");
        assert_eq!(verdict(6.0), "APPROVE WITH REVISIONS");
        assert_eq!(verdict(4.0), "REVISE AND RESUBMIT");
        assert_eq!(verdict(1.0), "REJECT");
    }

    #[test]
    fn debate_logs_every_round() {
        let (_, log) = debate("save time with a tested pilot plan", 3);
        assert_eq!(log.iter().filter(|l| l.starts_with("[Judge]")).count(), 3);
    }
}
