use rand::{rngs::StdRng, Rng};

#[derive(Debug, Clone)]
pub struct PauseData {
    pub signature: String, // Generator string, eg. pause_1000ms or pause_[8000|12000]ms
    pub title: Option<String>, // Optional custom title
    pub sample_rate: u32,  // Sampling rate to generate samples at
    pub data: Vec<f32>, // Audio data samples, length == sample_rate * duration (determined from signature)
}

fn random_uint_in_range(min: u32, max: u32, rand_generator: &mut StdRng) -> u32 {
    let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
    rand_generator.random_range(lo..=hi)
}

/// Parse expressions like:
/// - 1000
/// - [8000|12000]
/// - [8000|12000&+2000]
/// - [8000|12000&-3000]
fn parse_duration_expr(duration_expr: &str, rand_generator: &mut StdRng) -> u32 {
    let expr = duration_expr.trim();

    // Simple fixed duration: 1000
    if !expr.starts_with('[') || !expr.ends_with(']') {
        return expr.parse::<u32>().unwrap_or(0);
    }

    // Bracketed form: [min|max] or [min|max&+d] or [min|max&-d]
    let inner = &expr[1..expr.len() - 1];

    let (range_part, adjust_part) = match inner.split_once('&') {
        Some((range, adjust)) => (range.trim(), Some(adjust.trim())),
        None => (inner.trim(), None),
    };

    let (min, max) = match range_part.split_once('|') {
        Some((min_s, max_s)) => (
            min_s.trim().parse::<u32>().unwrap_or(0),
            max_s.trim().parse::<u32>().unwrap_or(0),
        ),
        None => return 0,
    };

    let base = random_uint_in_range(min, max, rand_generator);

    match adjust_part {
        Some(adjust) if adjust.starts_with('+') => {
            let delta = adjust[1..].trim().parse::<u32>().unwrap_or(0);
            base.saturating_add(delta)
        }
        Some(adjust) if adjust.starts_with('-') => {
            let delta = adjust[1..].trim().parse::<u32>().unwrap_or(0);
            base.saturating_sub(delta)
        }
        _ => base,
    }
}

/// Parses a pause signature string and returns the duration in milliseconds and an optional title
///
/// If the pause signature requested a random value, it is evaluated here as well
fn parse_pause_signature(signature: &str, rand_generator: &mut StdRng) -> (u32, Option<String>) {
    if !signature.starts_with("pause_") {
        return (0, None);
    }
    let signature = &signature[6..]; // Remove "pause_"

    // Any combo of pause duration signatures can be followed by an optional title, separated by "ms". For example:
    // - pause_1000ms|Intro
    // - pause_[8000|12000]ms|Break
    // - pause_[8000|12000&+2000]ms|Break with extension
    // - pause_[8000|12000&-3000]ms|Break with shortening

    // Split at first "ms" so title can contain "ms" safely.
    let (duration_expr, title) = if let Some((left, right)) = signature.split_once("ms") {
        let parsed_title = right
            .trim()
            .strip_prefix('|')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        (left.trim(), parsed_title)
    } else {
        (signature.trim(), None)
    };

    let duration = parse_duration_expr(duration_expr, rand_generator);

    (duration, title)
}

pub fn create_pause(
    signature: &String,
    title: Option<String>,
    sample_rate: u32,
    rand_generator: &mut StdRng,
) -> PauseData {
    let (duration, overwrite_title) = parse_pause_signature(&signature, rand_generator);

    let title = if let Some(overwrite_title) = overwrite_title {
        Some(overwrite_title)
    } else {
        title
    };

    PauseData {
        signature: signature.clone(),
        title,
        sample_rate,
        data: vec![0.0; (sample_rate as u128 * duration as u128 / 1000) as usize],
    }
}
