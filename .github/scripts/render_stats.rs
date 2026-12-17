//! Renders the GitHub stats card (`stats-dark.svg` and `stats-light.svg`): five rows of
//! numbers and a rank circle, in the layout of github-readme-stats
//! (https://github.com/anuraghazra/github-readme-stats, MIT, (c) 2020 Anurag Hazra)
//! with `show_icons`, `hide_title`, `hide_border` and a transparent background.
//!
//! Usage: render_stats <out-dark.svg> <out-light.svg>  (TSV `key<TAB>count` on stdin)
//!
//! stdin holds exactly the keys `stars`, `commits`, `prs`, `issues`, `contributed`,
//! `reviews` and `followers`, in any order. The first five are shown; all but
//! `contributed` feed the rank.
//!
//! Standard library only. Build with `rustc --edition 2021 -O render_stats.rs`.

use std::env;
use std::fs;
use std::io::{self, Read};
use std::process;

/// The keys expected on stdin. The first five are the rows, in drawing order.
const KEYS: [&str; 7] = ["stars", "commits", "prs", "issues", "contributed", "reviews", "followers"];
const STARS: usize = 0;
const COMMITS: usize = 1;
const PRS: usize = 2;
const ISSUES: usize = 3;
const REVIEWS: usize = 5;
const FOLLOWERS: usize = 6;

/// Row labels, in the order of the first five `KEYS`. A colon is added when drawn.
const LABELS: [&str; 5] = [
    "Total Stars Earned",
    "Total Commits (last year)",
    "Total PRs",
    "Total Issues",
    "Contributed to (last year)",
];

/// Row icons from github-readme-stats `src/common/icons.js` (MIT), in row order:
/// `star`, `commits`, `prs`, `issues`, `contribs`. Drawn with `fill-rule="evenodd"`.
const ICONS: [&str; 5] = [
    "M8 .25a.75.75 0 01.673.418l1.882 3.815 4.21.612a.75.75 0 01.416 1.279l-3.046 2.97.719 4.192a.75.75 0 01-1.088.791L8 12.347l-3.766 1.98a.75.75 0 01-1.088-.79l.72-4.194L.818 6.374a.75.75 0 01.416-1.28l4.21-.611L7.327.668A.75.75 0 018 .25zm0 2.445L6.615 5.5a.75.75 0 01-.564.41l-3.097.45 2.24 2.184a.75.75 0 01.216.664l-.528 3.084 2.769-1.456a.75.75 0 01.698 0l2.77 1.456-.53-3.084a.75.75 0 01.216-.664l2.24-2.183-3.096-.45a.75.75 0 01-.564-.41L8 2.694v.001z",
    "M1.643 3.143L.427 1.927A.25.25 0 000 2.104V5.75c0 .138.112.25.25.25h3.646a.25.25 0 00.177-.427L2.715 4.215a6.5 6.5 0 11-1.18 4.458.75.75 0 10-1.493.154 8.001 8.001 0 101.6-5.684zM7.75 4a.75.75 0 01.75.75v2.992l2.028.812a.75.75 0 01-.557 1.392l-2.5-1A.75.75 0 017 8.25v-3.5A.75.75 0 017.75 4z",
    "M7.177 3.073L9.573.677A.25.25 0 0110 .854v4.792a.25.25 0 01-.427.177L7.177 3.427a.25.25 0 010-.354zM3.75 2.5a.75.75 0 100 1.5.75.75 0 000-1.5zm-2.25.75a2.25 2.25 0 113 2.122v5.256a2.251 2.251 0 11-1.5 0V5.372A2.25 2.25 0 011.5 3.25zM11 2.5h-1V4h1a1 1 0 011 1v5.628a2.251 2.251 0 101.5 0V5A2.5 2.5 0 0011 2.5zm1 10.25a.75.75 0 111.5 0 .75.75 0 01-1.5 0zM3.75 12a.75.75 0 100 1.5.75.75 0 000-1.5z",
    "M8 1.5a6.5 6.5 0 100 13 6.5 6.5 0 000-13zM0 8a8 8 0 1116 0A8 8 0 010 8zm9 3a1 1 0 11-2 0 1 1 0 012 0zm-.25-6.25a.75.75 0 00-1.5 0v3.5a.75.75 0 001.5 0v-3.5z",
    "M2 2.5A2.5 2.5 0 014.5 0h8.75a.75.75 0 01.75.75v12.5a.75.75 0 01-.75.75h-2.5a.75.75 0 110-1.5h1.75v-2h-8a1 1 0 00-.714 1.7.75.75 0 01-1.072 1.05A2.495 2.495 0 012 11.5v-9zm10.5-1V9h-8c-.356 0-.694.074-1 .208V2.5a1 1 0 011-1h8zM5 12.25v3.25a.25.25 0 00.4.2l1.45-1.087a.25.25 0 01.3 0L8.6 15.7a.25.25 0 00.4-.2v-3.25a.25.25 0 00-.25-.25h-3.5a.25.25 0 00-.25.25z",
];

/// github-readme-stats' font stack for the stats card.
const FONT: &str = "'Segoe UI', Ubuntu, 'Helvetica Neue', Sans-Serif";

// Layout of a github-readme-stats card with five rows, icons, no title (its card
// height of 195 minus the 30 the hidden title frees), width 450 + 17 for the icons.
const WIDTH: u32 = 467;
const HEIGHT: u32 = 165;
/// Top of the first row, distance between rows, and the text baseline within a row.
const ROW_TOP: f64 = 25.0;
const LINE_HEIGHT: f64 = 25.0;
const TEXT_Y: f64 = 12.5;
const ICON_X: f64 = 25.0;
const LABEL_X: f64 = 50.0;
/// Left edge of the value column: 25 + 140 + 79.01.
const VALUE_X: f64 = 244.01;
const RING_CX: f64 = 380.5;
const RING_CY: f64 = 80.5;
const RING_R: f64 = 40.0;
const RING_STROKE: f64 = 6.0;
/// github-readme-stats draws the arc with a dash array of 250 (just under the
/// circumference of 251.33) and offsets it by the percentile's share of the circumference.
const RING_DASH: f64 = 250.0;

struct Theme {
    text: &'static str,
    accent: &'static str,
}

const DARK: Theme = Theme {
    text: "#f5f5f7",
    accent: "#58a6ff",
};

const LIGHT: Theme = Theme {
    text: "#1d1d1f",
    accent: "#0969da",
};

/// Reads the seven counts from the TSV, returned in `KEYS` order.
fn parse_stats(input: &str) -> Result<[u64; 7], String> {
    let mut values: [Option<u64>; 7] = [None; 7];
    for (index, raw) in input.lines().enumerate() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        let malformed = || format!("malformed input line {}: {:?}", index + 1, line);
        let mut fields = line.split('\t');
        let key = fields.next().unwrap_or("").trim();
        let value = fields.next().ok_or_else(malformed)?.trim();
        if fields.next().is_some() || key.is_empty() {
            return Err(malformed());
        }
        if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
            return Err(malformed());
        }
        let value: u64 = value.parse().map_err(|_| malformed())?;
        let slot = KEYS
            .iter()
            .position(|k| *k == key)
            .ok_or_else(|| format!("unknown key {:?} on input line {}", key, index + 1))?;
        if values[slot].is_some() {
            return Err(format!("duplicate key {:?} on input line {}", key, index + 1));
        }
        values[slot] = Some(value);
    }
    let missing: Vec<&str> = KEYS
        .iter()
        .zip(values.iter())
        .filter(|(_, v)| v.is_none())
        .map(|(k, _)| *k)
        .collect();
    if !missing.is_empty() {
        return Err(format!("missing key(s) on stdin: {}", missing.join(", ")));
    }
    let mut out = [0u64; 7];
    for (o, v) in out.iter_mut().zip(values.iter()) {
        *o = v.unwrap_or(0);
    }
    Ok(out)
}

// Rank, ported from github-readme-stats `src/calculateRank.js` for a card without
// `include_all_commits` (commits are last year's, so the commits median is 250).

fn exponential_cdf(x: f64) -> f64 {
    1.0 - 2f64.powf(-x)
}

fn log_normal_cdf(x: f64) -> f64 {
    // approximation
    x / (1.0 + x)
}

const COMMITS_MEDIAN: f64 = 250.0;
const COMMITS_WEIGHT: f64 = 2.0;
const PRS_MEDIAN: f64 = 50.0;
const PRS_WEIGHT: f64 = 3.0;
const ISSUES_MEDIAN: f64 = 25.0;
const ISSUES_WEIGHT: f64 = 1.0;
const REVIEWS_MEDIAN: f64 = 2.0;
const REVIEWS_WEIGHT: f64 = 1.0;
const STARS_MEDIAN: f64 = 50.0;
const STARS_WEIGHT: f64 = 4.0;
const FOLLOWERS_MEDIAN: f64 = 10.0;
const FOLLOWERS_WEIGHT: f64 = 1.0;
const THRESHOLDS: [f64; 9] = [1.0, 12.5, 25.0, 37.5, 50.0, 62.5, 75.0, 87.5, 100.0];
const LEVELS: [&str; 9] = ["S", "A+", "A", "A-", "B+", "B", "B-", "C+", "C"];

/// Percentile (0 to 100, lower is better) for the stats in `KEYS` order.
fn percentile(stats: &[u64; 7]) -> f64 {
    let total_weight = COMMITS_WEIGHT
        + PRS_WEIGHT
        + ISSUES_WEIGHT
        + REVIEWS_WEIGHT
        + STARS_WEIGHT
        + FOLLOWERS_WEIGHT;
    let v = |i: usize| stats[i] as f64;
    let rank = 1.0
        - (COMMITS_WEIGHT * exponential_cdf(v(COMMITS) / COMMITS_MEDIAN)
            + PRS_WEIGHT * exponential_cdf(v(PRS) / PRS_MEDIAN)
            + ISSUES_WEIGHT * exponential_cdf(v(ISSUES) / ISSUES_MEDIAN)
            + REVIEWS_WEIGHT * exponential_cdf(v(REVIEWS) / REVIEWS_MEDIAN)
            + STARS_WEIGHT * log_normal_cdf(v(STARS) / STARS_MEDIAN)
            + FOLLOWERS_WEIGHT * log_normal_cdf(v(FOLLOWERS) / FOLLOWERS_MEDIAN))
            / total_weight;
    rank * 100.0
}

/// The letter for a percentile: the first threshold it does not exceed.
fn level(percentile: f64) -> &'static str {
    THRESHOLDS
        .iter()
        .position(|t| percentile <= *t)
        .map(|i| LEVELS[i])
        .unwrap_or(LEVELS[LEVELS.len() - 1])
}

/// Dash offset of the arc, as github-readme-stats' `calculateCircleProgress(100 - percentile)`.
fn arc_offset(percentile: f64) -> f64 {
    let progress = (100.0 - percentile).clamp(0.0, 100.0);
    let c = std::f64::consts::PI * (RING_R * 2.0);
    (100.0 - progress) / 100.0 * c
}

/// 1348 -> "1,348".
fn group_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// Escapes text for use in SVG text content and attribute values.
fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Accessible description of the whole card.
fn aria_label(stats: &[u64; 7], letter: &str) -> String {
    let rows: Vec<String> = LABELS
        .iter()
        .enumerate()
        .map(|(i, label)| format!("{}: {}", label, group_thousands(stats[i])))
        .collect();
    format!("GitHub stats. {}. Rank: {}", rows.join(", "), letter)
}

/// Renders the card for one colour theme.
fn render_svg(stats: &[u64; 7], theme: &Theme) -> String {
    let pct = percentile(stats);
    let letter = level(pct);
    // The draw-in starts from an empty arc, as github-readme-stats' `calculateCircleProgress(0)`.
    let empty = arc_offset(100.0);
    let mut s = String::with_capacity(8192);

    s.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" fill=\"none\" role=\"img\" aria-label=\"{label}\">\n",
        w = WIDTH,
        h = HEIGHT,
        label = escape(&aria_label(stats, letter))
    ));
    s.push_str(&format!(
        "  <title>{}</title>\n",
        escape(&aria_label(stats, letter))
    ));
    s.push_str("  <style>\n");
    s.push_str(&format!(
        "    .stat {{ font: 700 14px {}; fill: {}; }}\n",
        FONT, theme.text
    ));
    s.push_str("    .value { font-variant-numeric: tabular-nums; }\n");
    s.push_str(&format!("    .icon {{ fill: {}; }}\n", theme.accent));
    s.push_str(&format!(
        "    .rank-circle-rim {{ stroke: {}; stroke-width: {}; opacity: 0.2; }}\n",
        theme.accent, RING_STROKE
    ));
    s.push_str(&format!(
        "    .rank-circle {{ stroke: {}; stroke-width: {}; stroke-linecap: round; opacity: 0.8; }}\n",
        theme.accent, RING_STROKE
    ));
    s.push_str(&format!(
        "    .rank-text {{ font: 800 24px {}; fill: {}; }}\n",
        FONT, theme.text
    ));
    s.push_str(&format!(
        "    @keyframes rankAnimation {{ from {{ stroke-dashoffset: {:.2}; }} }}\n",
        empty
    ));
    s.push_str("    @media (prefers-reduced-motion: no-preference) {\n");
    s.push_str("      .rank-circle { animation: rankAnimation 0.8s ease-in-out both; }\n");
    s.push_str("    }\n");
    s.push_str("  </style>\n");

    for (i, label) in LABELS.iter().enumerate() {
        let top = ROW_TOP + LINE_HEIGHT * i as f64;
        let baseline = top + TEXT_Y;
        s.push_str(&format!(
            "  <path class=\"icon\" fill-rule=\"evenodd\" transform=\"translate({:.2} {:.2})\" d=\"{}\"/>\n",
            ICON_X, top, ICONS[i]
        ));
        s.push_str(&format!(
            "  <text class=\"stat\" x=\"{:.2}\" y=\"{:.2}\">{}:</text>\n",
            LABEL_X,
            baseline,
            escape(label)
        ));
        s.push_str(&format!(
            "  <text class=\"stat value\" x=\"{:.2}\" y=\"{:.2}\">{}</text>\n",
            VALUE_X,
            baseline,
            group_thousands(stats[i])
        ));
    }

    s.push_str(&format!(
        "  <circle class=\"rank-circle-rim\" cx=\"{:.2}\" cy=\"{:.2}\" r=\"{:.2}\"/>\n",
        RING_CX, RING_CY, RING_R
    ));
    s.push_str(&format!(
        "  <circle class=\"rank-circle\" cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" stroke-dasharray=\"{d:.2}\" stroke-dashoffset=\"{o:.2}\" transform=\"rotate(-90 {cx:.2} {cy:.2})\"/>\n",
        cx = RING_CX,
        cy = RING_CY,
        r = RING_R,
        d = RING_DASH,
        o = arc_offset(pct)
    ));
    s.push_str(&format!(
        "  <text class=\"rank-text\" x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"middle\" dominant-baseline=\"central\">{}</text>\n",
        RING_CX,
        RING_CY,
        escape(letter)
    ));
    s.push_str("</svg>\n");
    s
}

/// Full pipeline: stats TSV -> (dark SVG, light SVG, percentile, letter).
fn render(tsv: &str) -> Result<(String, String, f64, &'static str), String> {
    let stats = parse_stats(tsv)?;
    let pct = percentile(&stats);
    Ok((
        render_svg(&stats, &DARK),
        render_svg(&stats, &LIGHT),
        pct,
        level(pct),
    ))
}

/// Writes `content` to `path` only if it differs from what is there. Returns true if written.
fn write_if_changed(path: &str, content: &str) -> Result<bool, String> {
    if let Ok(existing) = fs::read_to_string(path) {
        if existing == content {
            return Ok(false);
        }
    }
    fs::write(path, content).map_err(|e| format!("cannot write {}: {}", path, e))?;
    Ok(true)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        return Err("usage: render_stats <out-dark.svg> <out-light.svg> < stats.tsv".to_string());
    }
    let mut tsv = String::new();
    io::stdin()
        .read_to_string(&mut tsv)
        .map_err(|e| format!("cannot read stdin: {}", e))?;
    let (dark, light, pct, letter) = render(&tsv)?;
    println!("rank: {} (percentile {:.2})", letter, pct);
    for (path, content) in [(&args[1], &dark), (&args[2], &light)] {
        if write_if_changed(path, content)? {
            println!("{} updated", path);
        } else {
            println!("{} unchanged", path);
        }
    }
    Ok(())
}

fn main() {
    if let Err(message) = run() {
        eprintln!("render_stats: error: {}", message);
        process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TSV: &str =
        "stars\t2\ncommits\t1348\nprs\t185\nissues\t4\ncontributed\t2\nreviews\t0\nfollowers\t0\n";

    fn close(a: f64, b: f64, tolerance: f64) -> bool {
        (a - b).abs() <= tolerance
    }

    #[test]
    fn parses_stats_in_any_order() {
        assert_eq!(parse_stats(TSV).unwrap(), [2, 1348, 185, 4, 2, 0, 0]);
        let shuffled =
            "followers\t7\r\ncontributed\t5\n\nissues\t0\nreviews\t6\nprs\t3\ncommits\t2\nstars\t1\n";
        assert_eq!(parse_stats(shuffled).unwrap(), [1, 2, 3, 0, 5, 6, 7]);
    }

    #[test]
    fn stats_errors() {
        let err = parse_stats("stars\t1\ncommits\t2\n").unwrap_err();
        assert!(
            err.contains("missing") && err.contains("prs, issues, contributed, reviews, followers"),
            "{}",
            err
        );
        assert!(parse_stats("").unwrap_err().contains("missing"));
        let err = parse_stats(&format!("{}stars\t3\n", TSV)).unwrap_err();
        assert!(err.contains("duplicate") && err.contains("line 8"), "{}", err);
        let err = parse_stats(&format!("{}forks\t3\n", TSV)).unwrap_err();
        assert!(err.contains("unknown"), "{}", err);
        for bad in &[
            "stars 1\n",
            "stars\t\n",
            "stars\tabc\n",
            "stars\t-1\n",
            "stars\t+1\n",
            "stars\t1.5\n",
            "stars\t1\t2\n",
            "\t1\n",
            "stars\t99999999999999999999999\n",
        ] {
            let err = parse_stats(bad).unwrap_err();
            assert!(err.contains("malformed"), "{:?} gave {:?}", bad, err);
        }
    }

    #[test]
    fn thousands() {
        assert_eq!(group_thousands(0), "0");
        assert_eq!(group_thousands(7), "7");
        assert_eq!(group_thousands(999), "999");
        assert_eq!(group_thousands(1000), "1,000");
        assert_eq!(group_thousands(1348), "1,348");
        assert_eq!(group_thousands(123456), "123,456");
        assert_eq!(group_thousands(1234567), "1,234,567");
        assert_eq!(group_thousands(u64::MAX), "18,446,744,073,709,551,615");
    }

    #[test]
    fn cdfs() {
        assert_eq!(exponential_cdf(0.0), 0.0);
        assert_eq!(exponential_cdf(1.0), 0.5);
        assert_eq!(exponential_cdf(2.0), 0.75);
        assert_eq!(log_normal_cdf(0.0), 0.0);
        assert_eq!(log_normal_cdf(1.0), 0.5);
        assert_eq!(log_normal_cdf(3.0), 0.75);
    }

    #[test]
    fn rank_by_hand() {
        // Nothing at all: rank 1, percentile 100, "C".
        let p = percentile(&[0; 7]);
        assert_eq!(p, 100.0);
        assert_eq!(level(p), "C");
        // Every input at its median: each cdf is 0.5, so rank = 1 - 6/12 = 0.5.
        let p = percentile(&[50, 250, 50, 25, 999, 2, 10]);
        assert!(close(p, 50.0, 1e-9), "{}", p);
        assert_eq!(level(p), "B+");
        // Only stars at the median: 1 - 4 * 0.5 / 12 = 0.8333.
        let p = percentile(&[50, 0, 0, 0, 0, 0, 0]);
        assert!(close(p, 83.333_333, 1e-5), "{}", p);
        assert_eq!(level(p), "C+");
        // Today's numbers with no reviews or followers:
        // commits 2 * (1 - 2^-5.392) = 1.952368, prs 3 * (1 - 2^-3.7) = 2.769159,
        // issues 1 - 2^-0.16 = 0.104975, stars 4 * 0.04 / 1.04 = 0.153846;
        // 1 - 4.980348 / 12 = 0.584971.
        let p = percentile(&[2, 1348, 185, 4, 2, 0, 0]);
        assert!(close(p, 58.4971, 1e-3), "{}", p);
        assert_eq!(level(p), "B");
        // `contributed` does not count.
        assert_eq!(p, percentile(&[2, 1348, 185, 4, 500, 0, 0]));
        // Huge numbers approach rank 0: "S".
        let p = percentile(&[1_000_000, 100_000, 10_000, 10_000, 0, 10_000, 1_000_000]);
        assert!(p < 1.0, "{}", p);
        assert_eq!(level(p), "S");
    }

    #[test]
    fn levels_at_thresholds() {
        assert_eq!(level(0.0), "S");
        assert_eq!(level(1.0), "S");
        assert_eq!(level(1.01), "A+");
        assert_eq!(level(12.5), "A+");
        assert_eq!(level(12.51), "A");
        assert_eq!(level(25.0), "A");
        assert_eq!(level(37.5), "A-");
        assert_eq!(level(50.0), "B+");
        assert_eq!(level(62.5), "B");
        assert_eq!(level(62.51), "B-");
        assert_eq!(level(75.0), "B-");
        assert_eq!(level(87.5), "C+");
        assert_eq!(level(87.51), "C");
        assert_eq!(level(100.0), "C");
    }

    #[test]
    fn arc() {
        let c = std::f64::consts::PI * 80.0;
        assert_eq!(arc_offset(0.0), 0.0);
        assert!(close(arc_offset(50.0), c / 2.0, 1e-9));
        assert!(close(arc_offset(100.0), c, 1e-9));
        assert!(close(arc_offset(150.0), c, 1e-9));
        assert_eq!(arc_offset(-5.0), 0.0);
        let svg = render_svg(&[50, 250, 50, 25, 0, 2, 10], &DARK);
        assert!(svg.contains("stroke-dasharray=\"250.00\" stroke-dashoffset=\"125.66\""));
        assert!(svg.contains("from { stroke-dashoffset: 251.33; }"));
    }

    #[test]
    fn escapes_text() {
        assert_eq!(escape("a<b>&\"c'"), "a&lt;b&gt;&amp;&quot;c&#39;");
    }

    #[test]
    fn renders_card() {
        let (dark, light, pct, letter) = render(TSV).unwrap();
        assert_eq!(letter, "B");
        assert!(close(pct, 58.4971, 1e-3));
        for svg in [&dark, &light] {
            assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"467\" height=\"165\" viewBox=\"0 0 467 165\""));
            assert!(svg.ends_with("</svg>\n"));
            assert!(svg.contains("role=\"img\""));
            let label = "GitHub stats. Total Stars Earned: 2, Total Commits (last year): 1,348, Total PRs: 185, Total Issues: 4, Contributed to (last year): 2. Rank: B";
            assert!(svg.contains(&format!("aria-label=\"{}\"", label)));
            assert!(svg.contains(&format!("<title>{}</title>", label)));
            for label in &LABELS {
                assert_eq!(svg.matches(&format!(">{}:</text>", label)).count(), 1);
            }
            for value in &[">2</text>", ">1,348</text>", ">185</text>", ">4</text>"] {
                assert!(svg.contains(value), "{}", value);
            }
            assert!(svg.contains("dominant-baseline=\"central\">B</text>"));
            assert!(svg.contains("prefers-reduced-motion: no-preference"));
            // Only the namespace names a URL; nothing is loaded from outside.
            assert_eq!(svg.matches("http").count(), 1);
            assert!(!svg.contains("href"));
            assert!(!svg.contains("<script"));
            assert!(!svg.contains("<rect"));
            assert_eq!(svg.matches("<path ").count(), 5);
            // Values share one left edge.
            assert_eq!(svg.matches("class=\"stat value\" x=\"244.01\"").count(), 5);
        }
        assert!(dark.contains("#58a6ff") && dark.contains("#f5f5f7") && !dark.contains("#0969da"));
        assert!(light.contains("#0969da") && light.contains("#1d1d1f") && !light.contains("#58a6ff"));
        // Identical except for colours.
        let normalise =
            |s: &str, t: &Theme| s.replace(t.text, "TEXT").replace(t.accent, "ACCENT");
        assert_eq!(normalise(&dark, &DARK), normalise(&light, &LIGHT));
        // Deterministic.
        let again = render(TSV).unwrap();
        assert_eq!((again.0, again.1), (dark, light));
    }

    #[test]
    fn errors_bubble_up() {
        assert!(render("").unwrap_err().contains("missing"));
    }

    #[test]
    fn writes_only_on_change() {
        let dir = env::temp_dir().join(format!("render_stats_test_{}", process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("card.svg");
        let path = path.to_str().unwrap();
        let _ = fs::remove_file(path);
        assert!(write_if_changed(path, "a").unwrap());
        assert!(!write_if_changed(path, "a").unwrap());
        assert!(write_if_changed(path, "b").unwrap());
        assert_eq!(fs::read_to_string(path).unwrap(), "b");
        fs::remove_dir_all(&dir).unwrap();
    }
}
