//! Ngôn ngữ giao diện, dùng chung cho ứng dụng và bộ cài.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lang {
    Vi,
    #[default]
    En,
    Zh,
    Ko,
    Ja,
    Th,
}

/// Một câu ở mọi ngôn ngữ, theo thứ tự của `Lang::ALL`. Thiếu tiếng nào thì không biên dịch được.
pub type Words = [&'static str; Lang::ALL.len()];

impl Lang {
    pub const ALL: [Self; 6] = [Self::Vi, Self::En, Self::Zh, Self::Ko, Self::Ja, Self::Th];

    pub fn pick(self, words: Words) -> &'static str {
        words[self as usize]
    }

    pub fn code(self) -> &'static str {
        self.pick(["vi", "en", "zh", "ko", "ja", "th"])
    }

    /// Tên ngôn ngữ viết bằng chính ngôn ngữ đó.
    pub fn name(self) -> &'static str {
        self.pick(["Tiếng Việt", "English", "简体中文", "한국어", "日本語", "ไทย"])
    }

    /// Font Windows dành riêng cho chữ viết đó. Để Windows tự chọn thì chữ Hán của tiếng Trung và
    /// tiếng Nhật có thể lẫn dạng của nhau trong cùng một dòng.
    pub fn font(self) -> &'static str {
        self.pick(["Segoe UI", "Segoe UI", "Microsoft YaHei UI", "Malgun Gothic", "Yu Gothic UI", "Leelawadee UI"])
    }

    pub fn from_code(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.code().eq_ignore_ascii_case(s))
    }

    pub fn from_name(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.name() == s)
    }
}
