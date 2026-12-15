//! User-Agent provider matching `Faker\Provider\UserAgent`.

use crate::data::core_tables::{
    UA_LANGS, UA_LINUX_PROCESSORS, UA_MAC_PROCESSORS, UA_USER_AGENTS, UA_WINDOWS_PLATFORM_TOKENS,
};
use crate::generator::Generator;
use crate::providers::datetime::FakeDateTime;

const FIREFOX_EPOCH_START: i64 = 1_262_304_000; // 2010-01-01T00:00:00Z
const SAFARI_MOBILE_DEVICES: &[&str] = &["iPhone; CPU iPhone OS", "iPad; CPU OS"];

impl Generator {
    /// Returns a macOS processor token (`UserAgent::macProcessor`).
    pub fn mac_processor(&mut self) -> String {
        self.random_element(UA_MAC_PROCESSORS)
            .copied()
            .unwrap_or("Intel")
            .to_owned()
    }

    /// Returns a Linux processor token (`UserAgent::linuxProcessor`).
    pub fn linux_processor(&mut self) -> String {
        self.random_element(UA_LINUX_PROCESSORS)
            .copied()
            .unwrap_or("x86_64")
            .to_owned()
    }

    /// Returns a random browser user-agent string (`UserAgent::userAgent`).
    pub fn user_agent(&mut self) -> String {
        let choice = self.random_element(UA_USER_AGENTS).copied().unwrap_or("chrome");
        match choice {
            "firefox" => self.firefox(),
            "chrome" => self.chrome(),
            "internetExplorer" => self.internet_explorer(),
            "opera" => self.opera(),
            "safari" => self.safari(),
            "msedge" => self.msedge(),
            _ => self.chrome(),
        }
    }

    /// Returns a Chrome user-agent string (`UserAgent::chrome`).
    pub fn chrome(&mut self) -> String {
        let saf = format!("{}{}", self.number_between(531, 536), self.number_between(0, 2));
        let p0 = format!(
            "({}) AppleWebKit/{saf} (KHTML, like Gecko) Chrome/{}.0.{}.0 Mobile Safari/{saf}",
            self.linux_platform_token(),
            self.number_between(36, 40),
            self.number_between(800, 899),
        );
        let p1 = format!(
            "({}) AppleWebKit/{saf} (KHTML, like Gecko) Chrome/{}.0.{}.0 Mobile Safari/{saf}",
            self.windows_platform_token(),
            self.number_between(36, 40),
            self.number_between(800, 899),
        );
        let p2 = format!(
            "({}) AppleWebKit/{saf} (KHTML, like Gecko) Chrome/{}.0.{}.0 Mobile Safari/{saf}",
            self.mac_platform_token(),
            self.number_between(36, 40),
            self.number_between(800, 899),
        );
        let platforms = [p0, p1, p2];
        let picked = self.random_element(&platforms).cloned().unwrap_or_default();
        format!("Mozilla/5.0 {picked}")
    }

    /// Returns a Microsoft Edge user-agent string (`UserAgent::msedge`).
    pub fn msedge(&mut self) -> String {
        let saf = format!("{}.{}", self.number_between(531, 537), self.number_between(0, 2));
        let chrv = format!("{}.0", self.number_between(79, 99));

        let p0 = format!(
            "({}) AppleWebKit/{saf} (KHTML, like Gecko) Chrome/{chrv}.{}.{} Safari/{saf} Edg/{chrv}{}.{}",
            self.windows_platform_token(),
            self.number_between(4000, 4844),
            self.number_between(10, 99),
            self.number_between(1000, 1146),
            self.number_between(0, 99),
        );
        let p1 = format!(
            "({}) AppleWebKit/{saf} (KHTML, like Gecko) Chrome/{chrv}.{}.{} Safari/{saf} Edg/{chrv}{}.{}",
            self.mac_platform_token(),
            self.number_between(4000, 4844),
            self.number_between(10, 99),
            self.number_between(1000, 1146),
            self.number_between(0, 99),
        );
        let p2 = format!(
            "({}) AppleWebKit/{saf} (KHTML, like Gecko) Chrome/{chrv}.{}.{} Safari/{saf} EdgA/{chrv}{}.{}",
            self.linux_platform_token(),
            self.number_between(4000, 4844),
            self.number_between(10, 99),
            self.number_between(1000, 1146),
            self.number_between(0, 99),
        );
        let p3 = format!(
            "({}) AppleWebKit/{saf} (KHTML, like Gecko) Version/15.0 EdgiOS/{chrv}{}.{} Mobile/15E148 Safari/{saf}",
            self.ios_mobile_token(),
            self.number_between(1000, 1146),
            self.number_between(0, 99),
        );
        let platforms = [p0, p1, p2, p3];
        let picked = self.random_element(&platforms).cloned().unwrap_or_default();
        format!("Mozilla/5.0 {picked}")
    }

    /// Returns a Firefox user-agent string (`UserAgent::firefox`).
    pub fn firefox(&mut self) -> String {
        let now = self.now_timestamp();
        let ts = self.number_between(FIREFOX_EPOCH_START, now);
        let date_str = FakeDateTime::from_unix(ts, &self.default_timezone)
            .map_or_else(|_| "20200101".to_owned(), |d| d.format_php("Ymd"));
        let ver = format!("Gecko/{date_str} Firefox/{}.0", self.number_between(35, 37));

        let p0 = format!(
            "({}; {}; rv:1.9.{}.20) {ver}",
            self.windows_platform_token(),
            self.random_element(UA_LANGS).copied().unwrap_or("en-US"),
            self.number_between(0, 2),
        );
        let p1 = format!(
            "({}; rv:{}.0) {ver}",
            self.linux_platform_token(),
            self.number_between(5, 7),
        );
        let p2 = format!(
            "({} rv:{}.0) {ver}",
            self.mac_platform_token(),
            self.number_between(2, 6),
        );
        let platforms = [p0, p1, p2];
        let picked = self.random_element(&platforms).cloned().unwrap_or_default();
        format!("Mozilla/5.0 {picked}")
    }

    /// Returns a Safari user-agent string (`UserAgent::safari`).
    pub fn safari(&mut self) -> String {
        let saf = format!(
            "{}.{}.{}",
            self.number_between(531, 535),
            self.number_between(1, 50),
            self.number_between(1, 7),
        );
        let ver = if self.boolean(50) {
            format!("{}.{}", self.number_between(4, 5), self.number_between(0, 1))
        } else {
            format!("{}.0.{}", self.number_between(4, 5), self.number_between(1, 5))
        };

        let p0 = format!(
            "(Windows; U; {}) AppleWebKit/{saf} (KHTML, like Gecko) Version/{ver} Safari/{saf}",
            self.windows_platform_token(),
        );
        let p1 = format!(
            "({} rv:{}.0; {}) AppleWebKit/{saf} (KHTML, like Gecko) Version/{ver} Safari/{saf}",
            self.mac_platform_token(),
            self.number_between(2, 6),
            self.random_element(UA_LANGS).copied().unwrap_or("en-US"),
        );
        let p2 = format!(
            "({} {}_{}_{} like Mac OS X; {}) AppleWebKit/{saf} (KHTML, like Gecko) Version/{}.0.5 Mobile/8B{} Safari/6{saf}",
            self.random_element(SAFARI_MOBILE_DEVICES)
                .copied()
                .unwrap_or("iPhone; CPU iPhone OS"),
            self.number_between(7, 8),
            self.number_between(0, 2),
            self.number_between(1, 2),
            self.random_element(UA_LANGS).copied().unwrap_or("en-US"),
            self.number_between(3, 4),
            self.number_between(111, 119),
        );
        let platforms = [p0, p1, p2];
        let picked = self.random_element(&platforms).cloned().unwrap_or_default();
        format!("Mozilla/5.0 {picked}")
    }

    /// Returns an Opera user-agent string (`UserAgent::opera`).
    pub fn opera(&mut self) -> String {
        let p0 = format!(
            "({}; {}) Presto/2.{}.{} Version/{}.00",
            self.linux_platform_token(),
            self.random_element(UA_LANGS).copied().unwrap_or("en-US"),
            self.number_between(8, 12),
            self.number_between(160, 355),
            self.number_between(10, 12),
        );
        let p1 = format!(
            "({}; {}) Presto/2.{}.{} Version/{}.00",
            self.windows_platform_token(),
            self.random_element(UA_LANGS).copied().unwrap_or("en-US"),
            self.number_between(8, 12),
            self.number_between(160, 355),
            self.number_between(10, 12),
        );
        let platforms = [p0, p1];
        let major = self.number_between(8, 9);
        let minor = self.number_between(10, 99);
        let picked = self.random_element(&platforms).cloned().unwrap_or_default();
        format!("Opera/{major}.{minor} {picked}")
    }

    /// Returns an Internet Explorer user-agent string (`UserAgent::internetExplorer`).
    pub fn internet_explorer(&mut self) -> String {
        format!(
            "Mozilla/5.0 (compatible; MSIE {}.0; {}; Trident/{}.{})",
            self.number_between(5, 11),
            self.windows_platform_token(),
            self.number_between(3, 5),
            self.number_between(0, 1),
        )
    }

    /// Returns a Windows platform token (`UserAgent::windowsPlatformToken`).
    pub fn windows_platform_token(&mut self) -> String {
        self.random_element(UA_WINDOWS_PLATFORM_TOKENS)
            .copied()
            .unwrap_or("Windows NT 6.1")
            .to_owned()
    }

    /// Returns a macOS platform token (`UserAgent::macPlatformToken`).
    pub fn mac_platform_token(&mut self) -> String {
        format!(
            "Macintosh; {} Mac OS X 10_{}_{}",
            self.mac_processor(),
            self.number_between(5, 8),
            self.number_between(0, 9),
        )
    }

    /// Returns an iOS mobile platform token (`UserAgent::iosMobileToken`).
    pub fn ios_mobile_token(&mut self) -> String {
        format!(
            "iPhone; CPU iPhone OS {}_{} like Mac OS X",
            self.number_between(13, 15),
            self.number_between(0, 2),
        )
    }

    /// Returns a Linux platform token (`UserAgent::linuxPlatformToken`).
    pub fn linux_platform_token(&mut self) -> String {
        format!("X11; Linux {}", self.linux_processor())
    }
}
