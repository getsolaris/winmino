use std::collections::HashMap;

use crate::models::Ledge;
use crate::platform::{DisplayBounds, WindowRect};

const MIN_LEDGE_WIDTH_PX: f32 = 28.0;
const OCCLUSION_HEADROOM_PX: f32 = 16.0;
const OCCLUSION_BELOW_TOLERANCE_PX: f32 = 2.0;
const SCREEN_FLOOR_ID: u32 = u32::MAX;

/// Computes visible horizontal top-edge segments for front-to-back ordered windows.
/// Any portion of a window's top edge occluded by a front window is subtracted.
pub fn compute_visible_ledges(
    windows_front_to_back: &[WindowRect],
    display: DisplayBounds,
    velocities: &HashMap<u32, (f32, f32)>,
) -> Vec<Ledge> {
    let mut ledges = Vec::new();
    let display_left = display.x;
    let display_right = display.x + display.width;
    let display_top = display.y;
    let display_bottom = display.y + display.height;

    for (idx, win) in windows_front_to_back.iter().enumerate() {
        if win.y < display_top + 12.0 || win.y > display_bottom - 12.0 {
            continue;
        }

        let start = win.x.max(display_left);
        let end = (win.x + win.width).min(display_right);
        if end - start < MIN_LEDGE_WIDTH_PX {
            continue;
        }

        let mut intervals = vec![(start, end)];

        for front in &windows_front_to_back[..idx] {
            let front_bottom = front.y + front.height;
            // Front window blocks this top edge if it covers the edge or the clearance right above it
            let vertically_blocks = front.y <= win.y + OCCLUSION_BELOW_TOLERANCE_PX
                && front_bottom >= win.y - OCCLUSION_HEADROOM_PX;

            if !vertically_blocks {
                continue;
            }

            let occlude_start = front.x;
            let occlude_end = front.x + front.width;
            intervals = subtract_interval(&intervals, occlude_start, occlude_end);
            if intervals.is_empty() {
                break;
            }
        }

        let (vx, vy) = velocities.get(&win.id).copied().unwrap_or((0.0, 0.0));
        for (x1, x2) in intervals {
            if x2 - x1 >= MIN_LEDGE_WIDTH_PX {
                ledges.push(Ledge {
                    window_id: win.id,
                    x1,
                    x2,
                    y: win.y,
                    vx,
                    vy,
                    is_screen_floor: false,
                });
            }
        }
    }

    // Add bottom floor along the display so fallen dominoes settle cleanly on screen
    ledges.push(Ledge {
        window_id: SCREEN_FLOOR_ID,
        x1: display_left,
        x2: display_right,
        y: display_bottom - 4.0,
        vx: 0.0,
        vy: 0.0,
        is_screen_floor: true,
    });

    ledges
}

fn subtract_interval(intervals: &[(f32, f32)], cut_start: f32, cut_end: f32) -> Vec<(f32, f32)> {
    if cut_end <= cut_start {
        return intervals.to_vec();
    }

    let mut result = Vec::with_capacity(intervals.len() + 1);
    for &(a, b) in intervals {
        if cut_end <= a || cut_start >= b {
            result.push((a, b));
        } else {
            if cut_start > a {
                result.push((a, cut_start));
            }
            if cut_end < b {
                result.push((cut_end, b));
            }
        }
    }
    result
}

#[derive(Debug, Default)]
pub struct WindowTracker {
    prev_positions: HashMap<u32, (f32, f32)>,
}

#[derive(Debug, Clone)]
pub struct TrackedWindows {
    pub ledges: Vec<Ledge>,
    pub deltas: HashMap<u32, (f32, f32)>,
    pub window_count: usize,
}

impl WindowTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update(
        &mut self,
        windows_front_to_back: &[WindowRect],
        display: DisplayBounds,
        dt: f32,
    ) -> TrackedWindows {
        let safe_dt = dt.max(1.0 / 240.0);
        let mut next_positions = HashMap::with_capacity(windows_front_to_back.len());
        let mut velocities = HashMap::with_capacity(windows_front_to_back.len());
        let mut deltas = HashMap::with_capacity(windows_front_to_back.len());

        for win in windows_front_to_back {
            if let Some(&(prev_x, prev_y)) = self.prev_positions.get(&win.id) {
                let dx = win.x - prev_x;
                let dy = win.y - prev_y;
                if dx.abs() > 0.01 || dy.abs() > 0.01 {
                    deltas.insert(win.id, (dx, dy));
                    velocities.insert(win.id, (dx / safe_dt, dy / safe_dt));
                }
            }
            next_positions.insert(win.id, (win.x, win.y));
        }

        self.prev_positions = next_positions;
        let ledges = compute_visible_ledges(windows_front_to_back, display, &velocities);

        TrackedWindows {
            ledges,
            deltas,
            window_count: windows_front_to_back.len(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn display() -> DisplayBounds {
        DisplayBounds {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        }
    }

    fn win(id: u32, x: f32, y: f32, width: f32, height: f32) -> WindowRect {
        WindowRect {
            id,
            pid: 100 + id,
            x,
            y,
            width,
            height,
            layer: 0,
        }
    }

    #[test]
    fn splits_back_window_top_edge_when_front_window_covers_middle() {
        let front = win(1, 300.0, 150.0, 200.0, 300.0);
        let back = win(2, 100.0, 200.0, 600.0, 400.0);

        let ledges = compute_visible_ledges(&[front, back], display(), &HashMap::new());
        let back_ledges: Vec<&Ledge> = ledges.iter().filter(|l| l.window_id == 2).collect();

        assert_eq!(back_ledges.len(), 2);
        assert!((back_ledges[0].x1 - 100.0).abs() < 0.01);
        assert!((back_ledges[0].x2 - 300.0).abs() < 0.01);
        assert!((back_ledges[1].x1 - 500.0).abs() < 0.01);
        assert!((back_ledges[1].x2 - 700.0).abs() < 0.01);
    }

    #[test]
    fn removes_completely_occluded_window_ledge() {
        let front = win(1, 50.0, 100.0, 700.0, 500.0);
        let back = win(2, 100.0, 200.0, 500.0, 300.0);

        let ledges = compute_visible_ledges(&[front, back], display(), &HashMap::new());
        assert!(ledges.iter().all(|l| l.window_id != 2));
        assert!(ledges.iter().any(|l| l.window_id == 1));
        assert!(ledges.iter().any(|l| l.is_screen_floor));
    }

    #[test]
    fn keeps_lower_window_visible_when_front_window_is_higher_without_blocking() {
        let upper = win(1, 100.0, 80.0, 400.0, 150.0); // bottom = 230
        let lower = win(2, 100.0, 320.0, 400.0, 300.0); // top = 320 (90px below)

        let ledges = compute_visible_ledges(&[upper, lower], display(), &HashMap::new());
        let lower_ledges: Vec<&Ledge> = ledges.iter().filter(|l| l.window_id == 2).collect();

        assert_eq!(lower_ledges.len(), 1);
        assert!((lower_ledges[0].x1 - 100.0).abs() < 0.01);
        assert!((lower_ledges[0].x2 - 500.0).abs() < 0.01);
    }

    #[test]
    fn tracks_window_movement_deltas_and_velocities() {
        let mut tracker = WindowTracker::new();
        let w1 = win(10, 200.0, 250.0, 500.0, 300.0);
        let first = tracker.update(&[w1], display(), 0.05);
        assert!(first.deltas.is_empty());

        let w1_moved = win(10, 240.0, 260.0, 500.0, 300.0);
        let second = tracker.update(&[w1_moved], display(), 0.05);
        assert_eq!(second.deltas.get(&10), Some(&(40.0, 10.0)));

        let ledge = second
            .ledges
            .iter()
            .find(|l| l.window_id == 10)
            .expect("ledge exists");
        assert!((ledge.vx - 800.0).abs() < 0.1);
        assert!((ledge.vy - 200.0).abs() < 0.1);
    }

    #[test]
    fn clamps_ledges_to_negative_coordinate_secondary_display() {
        let secondary = DisplayBounds {
            x: -1920.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        };
        let w = win(7, -2000.0, 300.0, 400.0, 300.0);
        let ledges = compute_visible_ledges(&[w], secondary, &HashMap::new());
        let ledge = ledges
            .iter()
            .find(|l| l.window_id == 7)
            .expect("clamped ledge");
        assert!((ledge.x1 - (-1920.0)).abs() < 0.01);
        assert!((ledge.x2 - (-1600.0)).abs() < 0.01);
    }
}
