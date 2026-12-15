//! DateTime provider matching `Faker\Provider\DateTime`.

use jiff::tz::TimeZone;
use jiff::{Timestamp, ToSpan, ZonedDateTime};

use crate::data::core_tables::CENTURIES;
use crate::error::{FakerError, Result};
use crate::generator::Generator;

/// Minimum timestamp used by PHP 64-bit `DateTime::dateTimeAD()` (`0001-01-01` approx).
pub const DATE_TIME_AD_MIN: i64 = -62_135_597_361;

/// Timezone-aware timestamp returned by [`Generator`] date/time methods.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FakeDateTime {
    zoned: ZonedDateTime,
}

impl FakeDateTime {
    /// Creates a [`FakeDateTime`] from a Unix timestamp (seconds) and IANA timezone name.
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if the timestamp is out of range or the timezone is invalid.
    pub fn from_unix(timestamp: i64, timezone: &str) -> Result<Self> {
        let ts = Timestamp::from_second(timestamp)
            .map_err(|e| FakerError::invalid_argument(format!("invalid timestamp: {e}")))?;
        let tz = resolve_tz(timezone)?;
        Ok(Self {
            zoned: ZonedDateTime::new(ts, tz),
        })
    }

    /// Unix timestamp in seconds.
    #[must_use]
    pub fn timestamp(&self) -> i64 {
        self.zoned.timestamp().as_second()
    }

    /// Calendar year.
    #[must_use]
    pub fn year(&self) -> i16 {
        self.zoned.year()
    }

    /// Calendar month (`1..=12`).
    #[must_use]
    pub fn month(&self) -> i8 {
        self.zoned.month()
    }

    /// Day of month (`1..=31`).
    #[must_use]
    pub fn day(&self) -> i8 {
        self.zoned.day()
    }

    /// Underlying `jiff::ZonedDateTime` value.
    #[must_use]
    pub fn as_zoned(&self) -> &ZonedDateTime {
        &self.zoned
    }

    /// Formats using PHP `DateTime::format` tokens (`Y`, `y`, `m`, `n`, `d`, `j`, `H`, `G`, `h`,
    /// `g`, `i`, `s`, `a`, `A`, `l`, `D`, `F`, `M`, `O`, `P`, `T`, `U`, `c`, `w`, `N`, `z`, `t`, `L`).
    #[must_use]
    pub fn format_php(&self, format: &str) -> String {
        let mut out = String::with_capacity(format.len() + 8);
        let mut chars = format.chars();
        while let Some(c) = chars.next() {
            if c == '\\' {
                if let Some(escaped) = chars.next() {
                    out.push(escaped);
                }
                continue;
            }
            match c {
                'Y' => out.push_str(&format!("{:04}", self.zoned.year())),
                'y' => out.push_str(&format!("{:02}", self.zoned.year().rem_euclid(100))),
                'm' => out.push_str(&format!("{:02}", self.zoned.month())),
                'n' => out.push_str(&self.zoned.month().to_string()),
                'd' => out.push_str(&format!("{:02}", self.zoned.day())),
                'j' => out.push_str(&self.zoned.day().to_string()),
                'H' => out.push_str(&format!("{:02}", self.zoned.hour())),
                'G' => out.push_str(&self.zoned.hour().to_string()),
                'h' => {
                    let h = hour12(self.zoned.hour());
                    out.push_str(&format!("{h:02}"));
                }
                'g' => out.push_str(&hour12(self.zoned.hour()).to_string()),
                'i' => out.push_str(&format!("{:02}", self.zoned.minute())),
                's' => out.push_str(&format!("{:02}", self.zoned.second())),
                'a' => out.push_str(if self.zoned.hour() < 12 { "am" } else { "pm" }),
                'A' => out.push_str(if self.zoned.hour() < 12 { "AM" } else { "PM" }),
                'l' => out.push_str(weekday_long(self.zoned.weekday())),
                'D' => out.push_str(weekday_short(self.zoned.weekday())),
                'F' => out.push_str(month_long(self.zoned.month())),
                'M' => out.push_str(month_short(self.zoned.month())),
                'O' => {
                    let secs = self.zoned.offset().seconds();
                    let sign = if secs < 0 { '-' } else { '+' };
                    let abs = secs.unsigned_abs();
                    let hh = abs / 3600;
                    let mm = (abs % 3600) / 60;
                    out.push_str(&format!("{sign}{hh:02}{mm:02}"));
                }
                'P' => {
                    let secs = self.zoned.offset().seconds();
                    let sign = if secs < 0 { '-' } else { '+' };
                    let abs = secs.unsigned_abs();
                    let hh = abs / 3600;
                    let mm = (abs % 3600) / 60;
                    out.push_str(&format!("{sign}{hh:02}:{mm:02}"));
                }
                'T' => out.push_str(self.zoned.time_zone().iana_name().unwrap_or("UTC")),
                'U' => out.push_str(&self.timestamp().to_string()),
                'c' => out.push_str(&self.format_php("Y-m-d\\TH:i:sP")),
                'w' => {
                    let w = match self.zoned.weekday() {
                        jiff::civil::Weekday::Sunday => 0,
                        jiff::civil::Weekday::Monday => 1,
                        jiff::civil::Weekday::Tuesday => 2,
                        jiff::civil::Weekday::Wednesday => 3,
                        jiff::civil::Weekday::Thursday => 4,
                        jiff::civil::Weekday::Friday => 5,
                        jiff::civil::Weekday::Saturday => 6,
                    };
                    out.push_str(&w.to_string());
                }
                'N' => out.push_str(&self.zoned.weekday().to_monday_one_offset().to_string()),
                'z' => out.push_str(&(self.zoned.day_of_year() - 1).to_string()),
                't' => out.push_str(&self.zoned.days_in_month().to_string()),
                'L' => out.push(if self.zoned.in_leap_year() { '1' } else { '0' }),
                other => out.push(other),
            }
        }
        out
    }

    /// Formats matching PHP `\DateTime::ISO8601` (`Y-m-d\TH:i:sO`).
    #[must_use]
    pub fn to_iso8601(&self) -> String {
        self.format_php("Y-m-d\\TH:i:sO")
    }
}

impl Generator {
    /// Sets the default timezone for date/time formatters (`DateTime::setDefaultTimezone`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `timezone` is not a valid IANA timezone name.
    pub fn set_default_timezone(&mut self, timezone: Option<&str>) -> Result<()> {
        match timezone {
            None => {
                self.default_timezone = "UTC".to_owned();
                Ok(())
            }
            Some(tz) => {
                let _ = resolve_tz(tz)?;
                self.default_timezone = tz.to_owned();
                Ok(())
            }
        }
    }

    /// Returns the default timezone name (`DateTime::getDefaultTimezone`).
    #[must_use]
    pub fn default_timezone(&self) -> &str {
        &self.default_timezone
    }

    /// Returns a Unix timestamp between `0` (1970-01-01) and `max` (`DateTime::unixTime`).
    pub fn unix_time(&mut self, max: Option<i64>) -> i64 {
        let max_ts = max.unwrap_or_else(|| self.now_timestamp());
        self.number_between(0, max_ts)
    }

    /// Returns a [`FakeDateTime`] between 1970-01-01 and `max` (`DateTime::dateTime`).
    pub fn date_time(&mut self, max: Option<i64>, timezone: Option<&str>) -> Result<FakeDateTime> {
        let ts = self.unix_time(max);
        let tz = timezone.unwrap_or(&self.default_timezone).to_owned();
        FakeDateTime::from_unix(ts, &tz)
    }

    /// Returns a [`FakeDateTime`] between year 0001 and `max` (`DateTime::dateTimeAD`).
    pub fn date_time_ad(&mut self, max: Option<i64>, timezone: Option<&str>) -> Result<FakeDateTime> {
        let max_ts = max.unwrap_or_else(|| self.now_timestamp());
        let ts = self.number_between(DATE_TIME_AD_MIN, max_ts);
        let tz = timezone.unwrap_or(&self.default_timezone).to_owned();
        FakeDateTime::from_unix(ts, &tz)
    }

    /// Returns an ISO 8601 date-time string (`DateTime::iso8601`).
    pub fn iso8601(&mut self, max: Option<i64>) -> Result<String> {
        Ok(self.date_time(max, None)?.to_iso8601())
    }

    /// Returns a formatted date string (`DateTime::date`, default format `"Y-m-d"`).
    pub fn date(&mut self, format: &str, max: Option<i64>) -> Result<String> {
        Ok(self.date_time(max, None)?.format_php(format))
    }

    /// Returns a formatted time string (`DateTime::time`, default format `"H:i:s"`).
    pub fn time(&mut self, format: &str, max: Option<i64>) -> Result<String> {
        Ok(self.date_time(max, None)?.format_php(format))
    }

    /// Returns a [`FakeDateTime`] between `start_ts` and `end_ts` inclusive (`DateTime::dateTimeBetween`).
    ///
    /// # Errors
    /// Returns [`FakerError::InvalidArgument`] if `start_ts > end_ts` or `timezone` is invalid.
    pub fn date_time_between(
        &mut self,
        start_ts: i64,
        end_ts: i64,
        timezone: Option<&str>,
    ) -> Result<FakeDateTime> {
        if start_ts > end_ts {
            return Err(FakerError::invalid_argument(
                "Start date must be anterior to end date.",
            ));
        }
        let ts = self.number_between(start_ts, end_ts);
        let tz = timezone.unwrap_or(&self.default_timezone).to_owned();
        FakeDateTime::from_unix(ts, &tz)
    }

    /// Returns a [`FakeDateTime`] between `base_ts` and `base_ts + interval_seconds` (`DateTime::dateTimeInInterval`).
    pub fn date_time_in_interval(
        &mut self,
        base_ts: i64,
        interval_seconds: i64,
        timezone: Option<&str>,
    ) -> Result<FakeDateTime> {
        let other = base_ts.saturating_add(interval_seconds);
        let (start, end) = if base_ts <= other {
            (base_ts, other)
        } else {
            (other, base_ts)
        };
        self.date_time_between(start, end, timezone)
    }

    /// Returns a [`FakeDateTime`] within the last 100 years (`DateTime::dateTimeThisCentury`).
    pub fn date_time_this_century(&mut self, max: Option<i64>, timezone: Option<&str>) -> FakeDateTime {
        let now = self.now_timestamp();
        let start = shift_years(now, -100);
        let end = max.unwrap_or(now);
        let (lo, hi) = if start <= end { (start, end) } else { (end, start) };
        self.date_time_between(lo, hi, timezone)
            .unwrap_or_else(|_| FakeDateTime {
                zoned: ZonedDateTime::new(Timestamp::UNIX_EPOCH, TimeZone::UTC),
            })
    }

    /// Returns a [`FakeDateTime`] within the last 10 years (`DateTime::dateTimeThisDecade`).
    pub fn date_time_this_decade(
        &mut self,
        max: Option<i64>,
        timezone: Option<&str>,
    ) -> Result<FakeDateTime> {
        let now = self.now_timestamp();
        let start = shift_years(now, -10);
        let end = max.unwrap_or(now);
        self.date_time_between(start, end, timezone)
    }

    /// Returns a [`FakeDateTime`] within the current calendar year (`DateTime::dateTimeThisYear`).
    pub fn date_time_this_year(&mut self, max: Option<i64>, timezone: Option<&str>) -> Result<FakeDateTime> {
        let now = self.now_timestamp();
        let tz = resolve_tz(&self.default_timezone)?;
        let z = ZonedDateTime::new(Timestamp::from_second(now).unwrap_or(Timestamp::UNIX_EPOCH), tz);
        let start_z = z
            .with()
            .month(1)
            .day(1)
            .hour(0)
            .minute(0)
            .second(0)
            .build()
            .unwrap_or(z);
        let start = start_z.timestamp().as_second();
        let end = max.unwrap_or(now);
        self.date_time_between(start, end, timezone)
    }

    /// Returns a [`FakeDateTime`] within the last month (`DateTime::dateTimeThisMonth`).
    pub fn date_time_this_month(&mut self, max: Option<i64>, timezone: Option<&str>) -> Result<FakeDateTime> {
        let now = self.now_timestamp();
        let tz = resolve_tz(&self.default_timezone)?;
        let z = ZonedDateTime::new(Timestamp::from_second(now).unwrap_or(Timestamp::UNIX_EPOCH), tz);
        let start = z
            .checked_sub(1.month())
            .map_or(now.saturating_sub(30 * 86_400), |d| d.timestamp().as_second());
        let end = max.unwrap_or(now);
        self.date_time_between(start, end, timezone)
    }

    /// Returns `"am"` or `"pm"` (`DateTime::amPm`).
    pub fn am_pm(&mut self, max: Option<i64>) -> Result<String> {
        self.date("a", max)
    }

    /// Returns a zero-padded day of month `"01"..="31"` (`DateTime::dayOfMonth`).
    pub fn day_of_month(&mut self, max: Option<i64>) -> Result<String> {
        self.date("d", max)
    }

    /// Returns an English weekday name (`DateTime::dayOfWeek`).
    pub fn day_of_week(&mut self, max: Option<i64>) -> Result<String> {
        self.date("l", max)
    }

    /// Returns a zero-padded month `"01"..="12"` (`DateTime::month`).
    pub fn month(&mut self, max: Option<i64>) -> Result<String> {
        self.date("m", max)
    }

    /// Returns an English month name (`DateTime::monthName`).
    pub fn month_name(&mut self, max: Option<i64>) -> Result<String> {
        self.date("F", max)
    }

    /// Returns a four-digit year (`DateTime::year`).
    pub fn year(&mut self, max: Option<i64>) -> Result<String> {
        self.date("Y", max)
    }

    /// Returns a Roman numeral century `"I"`..`"XXI"` (`DateTime::century`).
    pub fn century(&mut self) -> String {
        self.random_element(CENTURIES)
            .copied()
            .unwrap_or("XXI")
            .to_owned()
    }

    /// Returns an IANA timezone identifier, optionally filtered by ISO 3166-1 alpha-2 country code (`DateTime::timezone`).
    pub fn timezone(&mut self, country_code: Option<&str>) -> Result<String> {
        if let Some(cc) = country_code {
            let upper = cc.to_ascii_uppercase();
            let zones = country_timezones(&upper).ok_or_else(|| {
                FakerError::invalid_argument(format!("unknown or unsupported country code `{cc}`"))
            })?;
            return Ok(self.random_element(zones).copied().unwrap_or("UTC").to_owned());
        }
        let mut all: Vec<String> = jiff::tz::db()
            .available()
            .map(|name| name.as_str().to_owned())
            .collect();
        all.sort();
        if all.is_empty() {
            return Ok("UTC".to_owned());
        }
        Ok(self
            .random_element(&all)
            .cloned()
            .unwrap_or_else(|| "UTC".to_owned()))
    }
}

pub(crate) fn resolve_tz(name: &str) -> Result<TimeZone> {
    if name.eq_ignore_ascii_case("UTC") || name.eq_ignore_ascii_case("GMT") {
        return Ok(TimeZone::UTC);
    }
    TimeZone::get(name).map_err(|e| FakerError::invalid_argument(format!("invalid timezone `{name}`: {e}")))
}

fn shift_years(unix_ts: i64, years: i64) -> i64 {
    let z = ZonedDateTime::new(
        Timestamp::from_second(unix_ts).unwrap_or(Timestamp::UNIX_EPOCH),
        TimeZone::UTC,
    );
    z.checked_add(years.years())
        .map_or(unix_ts.saturating_add(years * 365 * 86_400), |d| {
            d.timestamp().as_second()
        })
}

fn hour12(h: i8) -> i8 {
    let rem = h % 12;
    if rem == 0 { 12 } else { rem }
}

fn weekday_long(w: jiff::civil::Weekday) -> &'static str {
    match w {
        jiff::civil::Weekday::Monday => "Monday",
        jiff::civil::Weekday::Tuesday => "Tuesday",
        jiff::civil::Weekday::Wednesday => "Wednesday",
        jiff::civil::Weekday::Thursday => "Thursday",
        jiff::civil::Weekday::Friday => "Friday",
        jiff::civil::Weekday::Saturday => "Saturday",
        jiff::civil::Weekday::Sunday => "Sunday",
    }
}

fn weekday_short(w: jiff::civil::Weekday) -> &'static str {
    &weekday_long(w)[..3]
}

fn month_long(m: i8) -> &'static str {
    match m {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        12 => "December",
        _ => "January",
    }
}

fn month_short(m: i8) -> &'static str {
    &month_long(m)[..3]
}

fn country_timezones(cc: &str) -> Option<&'static [&'static str]> {
    match cc {
        "NL" => Some(&["Europe/Amsterdam"]),
        "BE" => Some(&["Europe/Brussels"]),
        "FR" => Some(&["Europe/Paris"]),
        "DE" => Some(&["Europe/Berlin", "Europe/Busingen"]),
        "GB" => Some(&["Europe/London"]),
        "US" => Some(&[
            "America/Adak",
            "America/Anchorage",
            "America/Boise",
            "America/Chicago",
            "America/Denver",
            "America/Detroit",
            "America/Indiana/Indianapolis",
            "America/Indiana/Knox",
            "America/Indiana/Marengo",
            "America/Indiana/Petersburg",
            "America/Indiana/Tell_City",
            "America/Indiana/Vevay",
            "America/Indiana/Vincennes",
            "America/Indiana/Winamac",
            "America/Juneau",
            "America/Kentucky/Louisville",
            "America/Kentucky/Monticello",
            "America/Los_Angeles",
            "America/Menominee",
            "America/Metlakatla",
            "America/New_York",
            "America/Nome",
            "America/North_Dakota/Beulah",
            "America/North_Dakota/Center",
            "America/North_Dakota/New_Salem",
            "America/Phoenix",
            "America/Sitka",
            "America/Yakutat",
            "Pacific/Honolulu",
        ]),
        "CH" => Some(&["Europe/Zurich"]),
        "AT" => Some(&["Europe/Vienna"]),
        "LU" => Some(&["Europe/Luxembourg"]),
        "ES" => Some(&["Africa/Ceuta", "Atlantic/Canary", "Europe/Madrid"]),
        "IT" => Some(&["Europe/Rome"]),
        "JP" => Some(&["Asia/Tokyo"]),
        _ => None,
    }
}
