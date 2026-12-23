//! Calendar dates and days since 1970-01-01T00:00 UTC, the project's clock.

/// Day number of a civil date, after Howard Hinnant's public-domain algorithm.
pub fn civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468
}

/// The civil date of a day number, the inverse of `civil`.
pub fn date(day: i64) -> (i64, i64, i64) {
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Day number of `YYYY-MM-DD`. Dates that do not exist give `None`.
pub fn day(s: &str) -> Option<i64> {
    let mut parts = s.splitn(3, '-').map(|v| {
        let digits = v.bytes().all(|b| b.is_ascii_digit());
        digits.then(|| v.parse::<i64>().ok()).flatten()
    });
    let ymd = (parts.next()??, parts.next()??, parts.next()??);
    let day = civil(ymd.0, ymd.1, ymd.2);
    (s.len() == 10 && date(day) == ymd).then_some(day)
}

/// `YYYY-MM-DD`, or the same with `THH:MM` or `THH:MM:SS`, always in UTC. A
/// final `Z` is allowed.
pub fn parse(s: &str) -> Option<f64> {
    let s = s.trim_end_matches('Z');
    let Some((d, clock)) = s.split_once('T') else {
        return day(s).map(|d| d as f64);
    };
    let mut parts = clock.splitn(3, ':').map(str::parse::<f64>);
    let h = parts.next()?.ok()?;
    let m = parts.next()?.ok()?;
    let sec = parts.next().unwrap_or(Ok(0.)).ok()?;
    let known = (0. ..24.).contains(&h) && (0. ..60.).contains(&m) && (0. ..61.).contains(&sec);
    known.then_some(day(d)? as f64 + (h * 3600. + m * 60. + sec) / 86400.)
}

/// To the nearest minute, such as `2017-08-21T18:26Z`.
pub fn show(t: f64) -> String {
    let minutes = (t * 1440.).round() as i64;
    let (y, m, d) = date(minutes.div_euclid(1440));
    let left = minutes.rem_euclid(1440);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}Z", left / 60, left % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_go_there_and_back() {
        assert_eq!(civil(1970, 1, 1), 0);
        assert_eq!(civil(2000, 1, 1), 10_957);
        for n in civil(1899, 12, 1)..civil(2041, 2, 1) {
            let (y, m, d) = date(n);
            assert_eq!(civil(y, m, d), n);
            assert_eq!(day(&format!("{y:04}-{m:02}-{d:02}")), Some(n));
        }
    }

    #[test]
    fn text_is_read_as_utc_or_refused() {
        assert_eq!(parse("1970-01-02T12:00"), Some(1.5));
        assert_eq!(parse("1970-01-02T00:00:43.2Z"), Some(1.0005));
        assert_eq!(parse("2000-01-01"), Some(10_957.));
        for bad in [
            "2001-02-29",
            "2001-13-01",
            "2001-1-01",
            "x",
            "",
            "2001-01-01T24:00",
        ] {
            assert_eq!(parse(bad), None, "{bad}");
        }
        assert_eq!(
            show(parse("2017-08-21T18:26").unwrap()),
            "2017-08-21T18:26Z"
        );
    }
}
