use crate::icons::LINK_ICON;
use crate::KNOWN_EXTENSIONS;
use regex::Regex;
use std::time::Duration;
use std::{cmp, ffi::OsStr, path::Path, sync::LazyLock};

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
struct Unit {
    suffix: &'static str,
    decimals: usize,
    expression: &'static str,
    name: &'static str,
}

#[rustfmt::skip]
const UNIT_LIST: &[Unit] = &[
    Unit { suffix: "",   decimals: 0, expression: "1024^0", name: "Byte"      },
    Unit { suffix: "kB", decimals: 0, expression: "1024^1", name: "Kilobyte"  },
    Unit { suffix: "MB", decimals: 1, expression: "1024^2", name: "Megabyte"  },
    Unit { suffix: "GB", decimals: 2, expression: "1024^3", name: "Gigabyte"  },
    Unit { suffix: "TB", decimals: 2, expression: "1024^4", name: "Terabyte"  },
    Unit { suffix: "PB", decimals: 2, expression: "1024^5", name: "Petabyte"  },
    Unit { suffix: "EB", decimals: 2, expression: "1024^6", name: "Exabyte"   },
    Unit { suffix: "ZB", decimals: 2, expression: "1024^7", name: "Zettabyte" },
    Unit { suffix: "YB", decimals: 2, expression: "1024^8", name: "Yottabyte" },
];

fn integer_log_base(b: u128, n: u128) -> u32 {
    if n < b {
        0
    } else {
        1 + integer_log_base(b, n / b)
    }
}

/// Returns a human readable string representation of
/// the unsigned integer `n`, nicely rounded.
/// ```
/// use procrustes::helpers::humanly_possible;
///
/// assert_eq!(humanly_possible(1024.0_f64.powi(8) as u128), "1.00YB");
/// ```
pub fn humanly_possible(n: u128) -> String {
    if n > 1 {
        let true_exp = integer_log_base(1024, n);
        let unit_idx = (true_exp as usize).min(UNIT_LIST.len() - 1);
        let quotient = n as f64 / 1024f64.powi(unit_idx as i32);
        let unit = &UNIT_LIST[unit_idx];
        format!("{:.*}{}", unit.decimals, quotient, unit.suffix)
    } else if n == 0 {
        "0".to_string()
    } else {
        "1".to_string()
    }
}

/// Returns a human readable string representation of
/// the unsigned integer `n`, nicely rounded.
///
/// NB Stops at exabytes.
/// ```
/// use procrustes::helpers::human_fine;
///
/// assert_eq!(human_fine(1024.0_f64.powi(6) as u64), "1.00EB");
/// ```
pub fn human_fine(n: u64) -> String {
    return humanly_possible(n as u128);
}

/// Shrinks `s` to the `limit`, removing an arbitrary
/// slice from the middle.
///
pub fn str_shrink(s: &str, limit: usize) -> String {
    let s: Vec<char> = s.chars().collect();
    let limit = cmp::max(10, limit);
    if s.len() > limit {
        let (head, tail) = s.split_at(s.len() / 2);
        let (hh, _) = head.split_at(limit / 2);
        let (_, tt) = tail.split_at(tail.len() - limit / 2);
        return format!(
            "{} {} {}",
            hh.iter().collect::<String>().trim(),
            LINK_ICON,
            tt.iter().collect::<String>().trim()
        );
    }
    s.into_iter().collect()
}

/// Returns true, if `path` has an audio file extension, otherwise false.
///
pub fn is_audiofile_ext(path: &Path) -> bool {
    KNOWN_EXTENSIONS
        .iter()
        .any(|ext| has_ext_of(path.to_str().unwrap(), ext))
}

pub fn has_ext_of(path: &str, ext: &str) -> bool {
    let p = path.to_uppercase();
    let e = ext.to_uppercase().replace('.', "");
    Path::new(&p).extension() == Some(OsStr::new(&e))
}

/// Format a duration for human display:
/// seconds with one decimal below a minute, minutes with integer
/// seconds at or above a minute.
///
/// ```
/// use std::time::Duration;
/// use procrustes::helpers::format_duration;
///
/// assert_eq!(format_duration(Duration::from_secs_f64(0.0)), "0.0s");
/// assert_eq!(format_duration(Duration::from_secs_f64(12.34)), "12.3s");
/// assert_eq!(format_duration(Duration::from_secs_f64(59.4)), "59.4s");
/// assert_eq!(format_duration(Duration::from_secs_f64(59.6)), "1m 0s");
/// assert_eq!(format_duration(Duration::from_secs(60)), "1m 0s");
/// assert_eq!(format_duration(Duration::from_secs_f64(65.4)), "1m 5s");
/// assert_eq!(format_duration(Duration::from_secs_f64(185.9)), "3m 6s");
/// ```
pub fn format_duration(d: Duration) -> String {
    let rounded = d.as_secs_f64().round() as u64;
    if rounded < 60 {
        format!("{:.1}s", d.as_secs_f64())
    } else {
        let (m, s) = (rounded / 60, rounded % 60);
        format!("{}m {}s", m, s)
    }
}

#[allow(dead_code)]
/// Returns a vector of integer numbers, embedded in `s`.
///
/// ```
/// use procrustes::helpers::str_strip_numbers;
///
/// assert_eq!(str_strip_numbers("ab11cdd02.144"), vec![11, 2, 144]);
/// assert_eq!(str_strip_numbers("foxtrot"), Vec::<u64>::new());
/// assert_eq!(str_strip_numbers("track1"), vec![1]);
/// assert_eq!(str_strip_numbers("123456789012345678901234567890"), vec![]);
/// ```
pub fn str_strip_numbers(s: &str) -> Vec<u64> {
    static RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());
    // iterate over all matches
    RE.find_iter(s)
        .filter_map(|digits| digits.as_str().parse().ok()) // Filter out numbers out of ixx range.
        .collect()
}
