//! The value grammars constraint validation reads: dates and times as
//! numbers that order like them (days since 1970-01-01, seconds since
//! midnight, both for `datetime-local`), back again for a message, and
//! HTML's valid email address.

/// A value of `kind` as a number on its type's own scale — days for `date`,
/// seconds for `time` and `datetime-local`, itself for `number` and `range`
/// — or `None` when it is not one.
pub(super) fn key(kind: &str, s: &str) -> Option<f64> {
    let (date, rest) = s.split_at(s.find(['T', ' ']).unwrap_or(s.len()));
    match kind {
        "date" => day(s),
        "time" => clock(s),
        "datetime-local" => Some(day(date)? * 86_400.0 + clock(rest.get(1..)?)?),
        _ => super::super::control::number(s)
            .then(|| s.parse().ok())
            .flatten(),
    }
}

/// `YYYY-MM-DD` as days since 1970-01-01 (the proleptic Gregorian calendar).
fn day(s: &str) -> Option<f64> {
    let (y, rest) = s.split_once('-')?;
    let (m, d) = rest.split_once('-')?;
    let (y, m) = (year(y)?, within(m, 1, 12)?);
    let d = within(d, 1, month_days(y, m))?;
    let (y, m) = if m <= 2.0 {
        (y - 1.0, m + 9.0)
    } else {
        (y, m - 3.0)
    };
    let era = (y / 400.0).floor();
    let yoe = y - era * 400.0;
    let doy = ((153.0 * m + 2.0) / 5.0).floor() + d - 1.0;
    Some(
        era * 146_097.0 + yoe * 365.0 + (yoe / 4.0).floor() - (yoe / 100.0).floor() + doy
            - 719_468.0,
    )
}

fn month_days(y: f64, m: f64) -> u32 {
    let leap = y % 4.0 == 0.0 && (y % 100.0 != 0.0 || y % 400.0 == 0.0);
    [
        31,
        28 + u32::from(leap),
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ][m as usize - 1]
}

/// Days since 1970-01-01 as (year, month, day).
pub(super) fn civil(days: f64) -> (i64, i64, i64) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// `HH:MM`, `HH:MM:SS` or `HH:MM:SS.fff` as seconds.
fn clock(s: &str) -> Option<f64> {
    let (h, rest) = s.split_once(':')?;
    let (m, sec) = rest
        .split_once(':')
        .map_or((rest, None), |(m, s)| (m, Some(s)));
    let (h, m) = (within(h, 0, 23)?, within(m, 0, 59)?);
    let sec = match sec {
        Some(rest) => {
            let (whole, frac) = rest.split_once('.').unwrap_or((rest, ""));
            let fine = frac.len() <= 3 && frac.bytes().all(|b| b.is_ascii_digit());
            let frac: f64 = format!("0.{frac}0").parse().ok().filter(|_| fine)?;
            within(whole, 0, 59)? + frac
        }
        None => 0.0,
    };
    Some(h * 3600.0 + m * 60.0 + sec)
}

fn year(s: &str) -> Option<f64> {
    (s.len() >= 4).then_some(())?;
    within(s, 1, u32::MAX)
}

/// Two or more ASCII digits (`year` checks its own width) naming `lo..=hi`.
fn within(s: &str, lo: u32, hi: u32) -> Option<f64> {
    let digits = s.len() >= 2 && s.bytes().all(|b| b.is_ascii_digit());
    let n: u32 = s.parse().ok().filter(|_| digits)?;
    (lo..=hi).contains(&n).then_some(f64::from(n))
}

/// HTML's valid email address: a local part of the allowed characters, `@`,
/// then dot-separated labels of letters, digits and inner hyphens. A domain
/// that is not ASCII is checked as IDNA writes it (Firefox 153:
/// `a@bücher.test` is valid, `ü@b` is not, and full-width digits are digits).
pub(super) fn email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    let ascii = match domain.is_ascii() {
        true => Some(domain.to_owned()),
        false => url::Host::parse(domain).ok().map(|h| h.to_string()),
    };
    let allowed = |c: char| c.is_ascii_alphanumeric() || ".!#$%&'*+/=?^_`{|}~-".contains(c);
    let label = |l: &str| {
        let inner = l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        (1..=63).contains(&l.len()) && inner && !l.starts_with('-') && !l.ends_with('-')
    };
    let domain_ok = ascii.is_some_and(|d| d.split('.').all(label));
    !local.is_empty() && local.chars().all(allowed) && domain_ok
}
