//! Breakpoints and easing shared by the shell views.

/// Which data columns fit in the downloads list at `content_width` (content area px,
/// window width minus the 178 px sidebar). Name and progress never hide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListColumns {
    pub size: bool,
    pub speed: bool,
    pub eta: bool,
}

pub const ETA_MIN: f32 = 800.0;
pub const SPEED_MIN: f32 = 660.0;
pub const SIZE_MIN: f32 = 580.0;

pub fn list_columns(content_width: f32) -> ListColumns {
    ListColumns {
        size: content_width >= SIZE_MIN,
        speed: content_width >= SPEED_MIN,
        eta: content_width >= ETA_MIN,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawerLayout {
    Wide,
    Narrow,
}

/// Three drawer columns from 1100 px windows up; two below that.
pub const WIDE_DRAWER_MIN: f32 = 1100.0;

pub fn drawer_layout(window_width: f32) -> DrawerLayout {
    if window_width >= WIDE_DRAWER_MIN {
        DrawerLayout::Wide
    } else {
        DrawerLayout::Narrow
    }
}

/// The standard curve `cubic-bezier(0.2, 0, 0, 1)`: fast start, soft landing.
pub fn ease_standard(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    // x(u) = 3(1-u)^2 u * 0.2 + u^3
    // y(u) = 3(1-u) u^2 + u^3
    let mut u = t;
    for _ in 0..8 {
        let x = bezier_x(u) - t;
        let dx = bezier_dx(u);
        if dx.abs() < 1e-6 {
            break;
        }
        u = (u - x / dx).clamp(0.0, 1.0);
    }
    bezier_y(u)
}

fn bezier_x(u: f32) -> f32 {
    let m = 1.0 - u;
    3.0 * m * m * u * 0.2 + u * u * u
}

fn bezier_dx(u: f32) -> f32 {
    let m = 1.0 - u;
    3.0 * m * m * 0.2 + 6.0 * m * u * (0.0 - 0.2) + 3.0 * u * u * (1.0 - 0.0)
}

fn bezier_y(u: f32) -> f32 {
    let m = 1.0 - u;
    3.0 * m * u * u + u * u * u
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_hide_in_order() {
        let all = list_columns(922.0);
        assert!(
            all.size && all.speed && all.eta,
            "1100 px window keeps every column"
        );
        let no_eta = list_columns(782.0);
        assert!(!no_eta.eta && no_eta.speed && no_eta.size);
        let min_window = list_columns(722.0);
        assert!(
            !min_window.eta && min_window.speed && min_window.size,
            "900 px window keeps speed and size"
        );
        let no_speed = list_columns(620.0);
        assert!(
            !no_speed.speed && no_speed.size && !no_speed.eta,
            "size outlives speed"
        );
        let tiny = list_columns(560.0);
        assert!(!tiny.size && !tiny.eta && !tiny.speed);
    }

    #[test]
    fn drawer_breaks_at_1100() {
        assert_eq!(drawer_layout(1100.0), DrawerLayout::Wide);
        assert_eq!(drawer_layout(1099.0), DrawerLayout::Narrow);
        assert_eq!(drawer_layout(900.0), DrawerLayout::Narrow);
    }

    #[test]
    fn ease_standard_endpoints_and_monotonic() {
        assert_eq!(ease_standard(0.0), 0.0);
        assert_eq!(ease_standard(1.0), 1.0);
        let mut prev = 0.0;
        for i in 1..=100 {
            let v = ease_standard(i as f32 / 100.0);
            assert!(v >= prev - 1e-5, "not monotonic at {i}: {v} < {prev}");
            prev = v;
        }
        // Fast start: at 25% of time more than a quarter of the distance is covered.
        assert!(ease_standard(0.25) > 0.25);
        // Soft landing: the last 10% of time covers less than 10% of the distance.
        assert!(1.0 - ease_standard(0.9) < 0.1);
    }
}
