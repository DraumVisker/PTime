//! Selected historical chronology. BCE years are signed historical years, not astronomical years.
//! Year-only records are not annual calendar events and never imply a precise day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoricalRecord {
    pub id: &'static str,
    pub year: i32,
    pub era: &'static str,
    pub name_en: &'static str,
    pub name_fa: &'static str,
    pub source: &'static str,
}
const CHRON: &str = "https://www.iranicaonline.org/articles/chronology-of-iranian-history-part-1/";
const PAHLAVI: &str = "https://www.iranicaonline.org/articles/administration-vii-pahlavi/";
const CALENDAR: &str =
    "https://www.iranicaonline.org/articles/calendars/calendars-ii-in-the-islamic-period/";
macro_rules! record {
    ($id:literal,$year:literal,$era:literal,$en:literal,$fa:literal,$source:expr) => {
        HistoricalRecord {
            id: $id,
            year: $year,
            era: $era,
            name_en: $en,
            name_fa: $fa,
            source: $source,
        }
    };
}
pub static HISTORY: &[HistoricalRecord] = &[
    record!(
        "cyrus-media",
        -550,
        "achaemenid",
        "Cyrus unites Persia and Media",
        "اتحاد پارس و ماد به دست کوروش",
        CHRON
    ),
    record!(
        "babylon",
        -539,
        "achaemenid",
        "Capture of Babylon by Cyrus",
        "فتح بابل به دست کوروش",
        CHRON
    ),
    record!(
        "cambyses-egypt",
        -525,
        "achaemenid",
        "Cambyses conquers Egypt",
        "فتح مصر به دست کمبوجیه",
        CHRON
    ),
    record!(
        "arsaces",
        -247,
        "parthian",
        "Foundation of the Arsacid dynasty",
        "بنیان‌گذاری دودمان اشکانی",
        CHRON
    ),
    record!(
        "ardashir",
        224,
        "sasanian",
        "Foundation of the Sasanian dynasty",
        "بنیان‌گذاری دودمان ساسانی",
        CHRON
    ),
    record!(
        "shapur",
        241,
        "sasanian",
        "Accession of Shapur I (chronology varies)",
        "آغاز فرمانروایی شاپور اول (با اختلاف در تاریخ‌گذاری)",
        CHRON
    ),
    record!(
        "safavid",
        1501,
        "safavid",
        "Foundation of Safavid rule",
        "بنیان‌گذاری حکومت صفوی",
        CHRON
    ),
    record!(
        "constitution",
        1906,
        "qajar",
        "Constitutional Revolution",
        "انقلاب مشروطه",
        PAHLAVI
    ),
    record!(
        "pahlavi-start",
        1925,
        "pahlavi",
        "Beginning of Pahlavi period",
        "آغاز دوران پهلوی",
        PAHLAVI
    ),
    record!(
        "imperial-era",
        1976,
        "pahlavi",
        "Introduction of the Shahanshahi calendar era",
        "آغاز کاربرد رسمی گاه‌شماری شاهنشاهی",
        CALENDAR
    ),
    record!(
        "darius-accession",
        -522,
        "achaemenid",
        "Accession of Darius I",
        "آغاز فرمانروایی داریوش بزرگ",
        "https://www.iranicaonline.org/articles/darius-iii/"
    ),
    record!(
        "xerxes-accession",
        -486,
        "achaemenid",
        "Accession of Xerxes I",
        "آغاز فرمانروایی خشایارشا",
        "https://www.iranicaonline.org/articles/chronology-of-iranian-history-part-1/"
    ),
    record!(
        "achaemenid-end",
        -330,
        "achaemenid",
        "End of Achaemenid rule",
        "پایان فرمانروایی هخامنشی",
        "https://www.iranicaonline.org/articles/iran-ii1-pre-islamic-times/"
    ),
    record!(
        "iran-name",
        1935,
        "pahlavi",
        "Request to use Iran in international correspondence",
        "درخواست کاربرد نام ایران در مکاتبات بین‌المللی",
        "https://www.iranicaonline.org/articles/chronology-of-iranian-history-part-3/"
    ),
    record!(
        "aryamehr-title",
        1965,
        "pahlavi",
        "Adoption of the Aryamehr title",
        "اعطای عنوان آریامهر",
        "https://www.iranicaonline.org/articles/iranian-identity-iv-19th-20th-centuries/"
    ),
    record!(
        "imperial-celebrations",
        1971,
        "pahlavi",
        "Celebration of 2,500 years of Persian monarchy",
        "جشن‌های دوهزار و پانصد ساله شاهنشاهی",
        "https://www.iranicaonline.org/articles/chronology-of-iranian-history-part-3/"
    ),
    record!(
        "calendar-restoration",
        1978,
        "pahlavi",
        "Return to the Solar Hijri calendar era",
        "بازگشت به مبدأ هجری شمسی",
        "https://www.iranicaonline.org/articles/chronology-of-iranian-history-part-4/"
    ),
];
fn normalize(value: &str) -> String {
    crate::events::search::normalize(value)
}
pub fn search_history(query: &str) -> Vec<&'static HistoricalRecord> {
    let query = normalize(query.trim());
    HISTORY
        .iter()
        .filter(|r| {
            [r.id, r.era, r.name_en, r.name_fa]
                .iter()
                .any(|v| normalize(v).contains(&query))
        })
        .collect()
}
