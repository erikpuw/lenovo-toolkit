//! Lịch sử mức pin và công suất 60 phút gần nhất để vẽ biểu đồ trang Pin.
//! Thời gian tính bằng giây từ lúc chạy, truyền vào từ ngoài để test không phụ thuộc đồng hồ.

use std::collections::VecDeque;

/// Độ dài cửa sổ biểu đồ.
pub const WINDOW_SECS: f64 = 3600.0;
/// Hai mẫu mức pin cách nhau ít hơn khoảng này thì bỏ mẫu sau.
const MIN_GAP_SECS: f64 = 5.0;
/// Hệ toạ độ đường vẽ biểu đồ mức pin (khớp `viewbox` trong `app.slint`).
pub const CHART_W: f32 = 1000.0;
pub const CHART_H: f32 = 200.0;
/// Hệ toạ độ đường vẽ công suất trong ô Sạc / xả.
const SPARK_W: f32 = 640.0;
const SPARK_H: f32 = 100.0;

#[derive(Debug, Clone, Copy)]
struct Sample {
    t: f64,
    percent: u8,
    ac: bool,
}

#[derive(Debug, Default)]
pub struct BatteryHistory {
    samples: VecDeque<Sample>,
    rates: VecDeque<(f64, i32)>,
}

/// Dữ liệu đã dựng sẵn cho phần biểu đồ của trang Pin.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Chart {
    /// Lệnh đường (SVG path) của đường mức pin và vùng tô bên dưới.
    pub line: String,
    pub area: String,
    /// Đường công suất cho ô Sạc / xả; rỗng nếu chưa đủ 2 mẫu.
    pub spark: String,
    /// Vị trí ngang của vạch "Cắm sạc" (0..CHART_W), `None` nếu không có lần cắm sạc nào trong cửa sổ.
    pub plug_x: Option<f32>,
    /// Vị trí dọc của điểm mới nhất (0..CHART_H).
    pub last_y: f32,
    /// Nhãn trục dọc: trên, giữa, dưới (%).
    pub axis: [i32; 3],
    /// Mức pin đã giảm trong cửa sổ (âm nếu pin tăng).
    pub used: i32,
    /// Công suất trung bình (W) từ các mẫu công suất đã có.
    pub avg_w: Option<f32>,
}

impl BatteryHistory {
    pub fn push_percent(&mut self, t: f64, percent: u8, ac: bool) {
        if self.samples.back().is_some_and(|s| t - s.t < MIN_GAP_SECS) {
            return;
        }
        self.samples.push_back(Sample { t, percent, ac });
        while self.samples.front().is_some_and(|s| t - s.t > WINDOW_SECS) {
            self.samples.pop_front();
        }
    }

    pub fn push_rate(&mut self, t: f64, rate_mw: i32) {
        self.rates.push_back((t, rate_mw));
        while self.rates.front().is_some_and(|r| t - r.0 > WINDOW_SECS) {
            self.rates.pop_front();
        }
    }

    /// Dựng biểu đồ tại thời điểm `now`; `None` khi chưa đủ 2 mẫu mức pin.
    pub fn chart(&self, now: f64) -> Option<Chart> {
        let start = now - WINDOW_SECS;
        let pts: Vec<Sample> = self.samples.iter().copied().filter(|s| s.t >= start).collect();
        if pts.len() < 2 {
            return None;
        }
        let min = i32::from(pts.iter().map(|s| s.percent).min()?);
        let span = ((100 - min).max(1) + 9) / 10 * 10;
        let span = span.clamp(20, 100);
        let lo = 100 - span;
        let x_of = |t: f64| ((t - start) / WINDOW_SECS) as f32 * CHART_W;
        let y_of = |p: u8| CHART_H * (1.0 - (f32::from(p) - lo as f32) / span as f32);

        let mut line = String::new();
        for (i, s) in pts.iter().enumerate() {
            let cmd = if i == 0 { 'M' } else { 'L' };
            line.push_str(&format!("{cmd} {:.1} {:.1} ", x_of(s.t), y_of(s.percent)));
        }
        let last = *pts.last()?;
        let (last_x, last_y) = (x_of(last.t), y_of(last.percent));
        let first_x = x_of(pts[0].t);
        let area = format!("{line}L {last_x:.1} {CHART_H:.1} L {first_x:.1} {CHART_H:.1} Z");

        // Lần cắm sạc gần nhất: mẫu đầu tiên có `ac` sau một mẫu không cắm.
        let plug_x = pts
            .windows(2)
            .rev()
            .find(|w| w[1].ac && !w[0].ac)
            .map(|w| x_of(w[1].t));

        let first = pts[0];
        Some(Chart {
            line: line.trim_end().to_string(),
            area,
            spark: self.spark(start),
            plug_x,
            last_y: last_y.clamp(0.0, CHART_H),
            axis: [100, 100 - span / 2, lo],
            used: i32::from(first.percent) - i32::from(last.percent),
            avg_w: self.avg_watts(start),
        })
    }

    fn avg_watts(&self, start: f64) -> Option<f32> {
        let v: Vec<f32> = self
            .rates
            .iter()
            .filter(|r| r.0 >= start)
            .map(|r| r.1.unsigned_abs() as f32 / 1000.0)
            .collect();
        (!v.is_empty()).then(|| v.iter().sum::<f32>() / v.len() as f32)
    }

    fn spark(&self, start: f64) -> String {
        let pts: Vec<(f64, i32)> = self.rates.iter().copied().filter(|r| r.0 >= start).collect();
        if pts.len() < 2 {
            return String::new();
        }
        let (t0, t1) = (pts[0].0, pts[pts.len() - 1].0);
        let lo = pts.iter().map(|r| r.1).min().unwrap_or(0);
        let hi = pts.iter().map(|r| r.1).max().unwrap_or(0);
        let mut out = String::new();
        for (i, (t, r)) in pts.iter().enumerate() {
            let x = if t1 > t0 { ((t - t0) / (t1 - t0)) as f32 * SPARK_W } else { 0.0 };
            let y = if hi > lo {
                SPARK_H - 5.0 - (r - lo) as f32 / (hi - lo) as f32 * (SPARK_H - 10.0)
            } else {
                SPARK_H / 2.0
            };
            out.push_str(&format!("{} {x:.1} {y:.1} ", if i == 0 { 'M' } else { 'L' }));
        }
        out.trim_end().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_two_samples() {
        let mut h = BatteryHistory::default();
        assert!(h.chart(10.0).is_none());
        h.push_percent(0.0, 80, false);
        assert!(h.chart(10.0).is_none());
    }

    #[test]
    fn builds_chart_with_axis_and_usage() {
        let mut h = BatteryHistory::default();
        h.push_percent(0.0, 91, false);
        h.push_percent(1800.0, 85, false);
        h.push_percent(3600.0, 79, false);
        let c = h.chart(3600.0).unwrap();
        assert_eq!(c.axis, [100, 85, 70]);
        assert_eq!(c.used, 12);
        assert!(c.line.starts_with("M 0.0 "));
        assert!(c.area.ends_with('Z'));
        assert_eq!(c.plug_x, None);
        assert!(c.avg_w.is_none());
    }

    #[test]
    fn marks_latest_plug_in_and_drops_old_samples() {
        let mut h = BatteryHistory::default();
        h.push_percent(0.0, 90, false); // sẽ rơi khỏi cửa sổ
        h.push_percent(4000.0, 80, false);
        h.push_percent(4010.0, 80, true);
        let c = h.chart(4010.0).unwrap();
        let x = c.plug_x.unwrap();
        assert!(x > 990.0 && x <= CHART_W);
        assert_eq!(c.used, 0);
    }

    #[test]
    fn skips_samples_closer_than_gap() {
        let mut h = BatteryHistory::default();
        h.push_percent(0.0, 80, false);
        h.push_percent(2.0, 79, false);
        h.push_percent(10.0, 78, false);
        assert_eq!(h.chart(10.0).unwrap().used, 2);
    }

    #[test]
    fn averages_absolute_power_and_builds_spark() {
        let mut h = BatteryHistory::default();
        h.push_percent(0.0, 80, false);
        h.push_percent(10.0, 79, false);
        h.push_rate(0.0, -10_000);
        h.push_rate(10.0, -20_000);
        let c = h.chart(10.0).unwrap();
        assert!((c.avg_w.unwrap() - 15.0).abs() < 0.01);
        assert!(c.spark.starts_with("M 0.0 "));
    }
}
