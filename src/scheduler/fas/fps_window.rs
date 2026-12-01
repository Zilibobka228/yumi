/*
 * Copyright (C) 2026 yuki
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

const WINDOW_SIZE: usize = 120;
const NS_PER_SECOND: f64 = 1_000_000_000.0;

pub(super) struct FpsWindow {
    // Store frame durations, not instantaneous FPS. The time-weighted FPS is
    // count / elapsed_time; averaging 1 / frame_time overweights short frames.
    buf: [u64; WINDOW_SIZE],
    pos: usize,
    len: usize,
    sum_ns: u128,
}

impl FpsWindow {
    pub(super) fn new() -> Self {
        Self {
            buf: [0; WINDOW_SIZE],
            pos: 0,
            len: 0,
            sum_ns: 0,
        }
    }

    pub(super) fn push_frame_delta_ns(&mut self, frame_delta_ns: u64) {
        if frame_delta_ns == 0 {
            return;
        }

        if self.len == WINDOW_SIZE {
            self.sum_ns -= self.buf[self.pos] as u128;
        } else {
            self.len += 1;
        }

        self.buf[self.pos] = frame_delta_ns;
        self.sum_ns += frame_delta_ns as u128;
        self.pos = (self.pos + 1) % WINDOW_SIZE;
    }

    #[inline]
    pub(super) fn count(&self) -> usize {
        self.len
    }

    // Correct time-weighted FPS: number of frames divided by their total time.
    #[inline]
    pub(super) fn mean(&self) -> f32 {
        if self.len == 0 || self.sum_ns == 0 {
            0.0
        } else {
            (self.len as f64 * NS_PER_SECOND / self.sum_ns as f64) as f32
        }
    }

    // The most recent N frames use the same time-weighted calculation.
    pub(super) fn recent_mean(&self, n: usize) -> f32 {
        let count = n.min(self.len);
        if count == 0 {
            return 0.0;
        }

        let mut sum_ns = 0u128;
        for i in 0..count {
            let idx = (self.pos + WINDOW_SIZE - 1 - i) % WINDOW_SIZE;
            sum_ns += self.buf[idx] as u128;
        }

        if sum_ns == 0 {
            0.0
        } else {
            (count as f64 * NS_PER_SECOND / sum_ns as f64) as f32
        }
    }

    // Keep the existing FPS-domain standard deviation semantics for gear
    // stability checks. This is intentionally separate from the time-weighted
    // mean used to decide whether the target frame rate is being sustained.
    pub(super) fn stddev(&self) -> f32 {
        if self.len < 2 {
            return 0.0;
        }

        let mut sum = 0.0f64;
        let mut sq_sum = 0.0f64;
        for &delta_ns in &self.buf[..self.len] {
            let fps = NS_PER_SECOND / delta_ns as f64;
            sum += fps;
            sq_sum += fps * fps;
        }
        let n = self.len as f64;
        let mean = sum / n;
        (sq_sum / n - mean * mean).max(0.0).sqrt() as f32
    }

    pub(super) fn clear(&mut self) {
        self.buf = [0; WINDOW_SIZE];
        self.pos = 0;
        self.len = 0;
        self.sum_ns = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::FpsWindow;

    #[test]
    fn mean_is_time_weighted_instead_of_arithmetic_mean_of_instant_fps() {
        let mut window = FpsWindow::new();
        window.push_frame_delta_ns(10_000_000); // 100 FPS
        window.push_frame_delta_ns(20_000_000); // 50 FPS

        // Two frames took 30ms: 2 / 0.03 = 66.67 FPS (not 75 FPS).
        assert!((window.mean() - 66.6667).abs() < 0.01);
    }

    #[test]
    fn recent_mean_uses_only_the_latest_frame_durations() {
        let mut window = FpsWindow::new();
        window.push_frame_delta_ns(10_000_000);
        window.push_frame_delta_ns(10_000_000);
        window.push_frame_delta_ns(20_000_000);

        assert!((window.recent_mean(2) - 66.6667).abs() < 0.01);
        assert!((window.recent_mean(1) - 50.0).abs() < 0.01);
    }

    #[test]
    fn ring_buffer_mean_tracks_evicted_samples() {
        let mut window = FpsWindow::new();
        for _ in 0..120 {
            window.push_frame_delta_ns(10_000_000);
        }
        window.push_frame_delta_ns(20_000_000);

        // 119 frames at 10ms plus one at 20ms.
        let expected = 120.0 / 1.21;
        assert!((window.mean() - expected).abs() < 0.01);
        assert_eq!(window.count(), 120);
    }

    #[test]
    fn zero_duration_is_ignored_and_clear_resets_the_window() {
        let mut window = FpsWindow::new();
        window.push_frame_delta_ns(0);
        assert_eq!(window.count(), 0);
        assert_eq!(window.mean(), 0.0);

        window.push_frame_delta_ns(16_666_667);
        window.clear();
        assert_eq!(window.count(), 0);
        assert_eq!(window.mean(), 0.0);
    }
}
