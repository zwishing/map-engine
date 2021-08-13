use serde::{Deserialize, Serialize};
use std::cmp;
use std::ops::Div;

/// A data window representing a section of a raster image
#[derive(Debug, Default, PartialEq, Copy, Clone, Serialize, Deserialize)]
pub struct Window {
    pub col_off: isize,
    pub row_off: isize,
    pub width: usize,
    pub height: usize,
}

impl Window {
    /// Create a new window.
    ///
    /// # Argument
    ///
    /// * `col_off` - Column pixel index of the upper-left corner
    /// * `row_off` - Row pixel index of the upper-left corner
    /// * `width` - Window width in pixels
    /// * `height` - Window height in pixels
    pub fn new(col_off: isize, row_off: isize, width: usize, height: usize) -> Self {
        Window {
            col_off,
            row_off,
            width,
            height,
        }
    }

    /// Get the start and end pixel indices in the row and column space
    pub fn toranges(self) -> ((isize, isize), (isize, isize)) {
        (
            (self.row_off, self.row_off + self.height as isize),
            (self.col_off, self.col_off + self.width as isize),
        )
    }

    /// Check if the window covers 0 pixels
    pub fn is_zero(self) -> bool {
        self.height == 0 || self.width == 0
    }
    /// Check if both windows intersect
    pub fn intersects(&self, other: &Window) -> bool {
        intersection(&[*self, *other]).is_some()
    }

    // pub fn from_slices(self, rows: (i32, i32), cols: (i32, i32), boudless: bool) -> Self {}
    // pub fn from_bounds(
    //     self,
    //     left: f64,
    //     bottom: f64,
    //     right: f64,
    //     top: f64,
    //     transform: GeoTransform,
    // ) -> Self {
    //     let (row_start, col_start) = transform.rowcol(left, top);
    //     let (row_stop, col_stop) = transform.rowcol(right, bottom);
    //     Self::new(
    //         row_start,
    //         col_start,
    //         col_stop - col_start,
    //         row_stop - row_start,
    //     )
    // }
}

impl Div<f64> for &Window {
    type Output = Window;

    fn div(self, rhs: f64) -> Window {
        Window::new(
            (self.col_off as f64 / rhs).floor() as isize,
            (self.row_off as f64 / rhs).floor() as isize,
            (self.width as f64 / rhs).ceil() as usize,
            (self.height as f64 / rhs).ceil() as usize,
        )
    }
}

// Finds the intersection of 2 windows.
//
// This is a private function used as the inner block of the
// reduce part of `intersection`.
// Users of this API should use `intersection` function directly.
fn intersection2(w0: Window, w1: Window) -> Window {
    if w0.is_zero() || w1.is_zero() {
        return Window::default();
    }

    let v0 = cmp::max(w0.col_off, w1.col_off);
    let v1 = cmp::min(
        w0.col_off + w0.width as isize,
        w1.col_off + w1.width as isize,
    );
    if v0 >= v1 {
        return Window::default();
    }

    let h0 = cmp::max(w0.row_off, w1.row_off);
    let h1 = cmp::min(
        w0.row_off + w0.height as isize,
        w1.row_off + w1.height as isize,
    );
    if h0 >= h1 {
        return Window::default();
    }

    Window {
        col_off: v0,
        row_off: h0,
        width: (v1 - v0) as usize,
        height: (h1 - h0) as usize,
    }
}

/// Find the intersect between multiple [`Window`]s.
///
/// # Arguments
///
/// * `windows` - Windows to intersect.
pub fn intersection(windows: &[Window]) -> Option<Window> {
    let windows = windows.to_vec();

    match windows.into_iter().reduce(intersection2) {
        None => None,
        Some(w) => {
            if w == Window::default() {
                None
            } else {
                Some(w)
            }
        }
    }
}

#[test]
fn test_intersection2() {
    let w0 = Window::new(0, 0, 10, 10);
    let w1 = Window::new(11, 11, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(0, 0, 0, 0));

    let w1 = Window::new(11, 11, 10, 10);
    let w0 = Window::new(0, 0, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(0, 0, 0, 0));

    let w0 = Window::new(0, 0, 10, 10);
    let w1 = Window::new(5, 5, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(5, 5, 5, 5));

    let w0 = Window::new(5, 5, 10, 10);
    let w1 = Window::new(5, 5, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(5, 5, 10, 10));

    let w0 = Window::new(5, 5, 10, 10);
    let w1 = Window::new(5, 5, 10, 10);
    assert_eq!(intersection2(w0, w1), Window::new(5, 5, 10, 10));

    let w0 = Window::new(0, 0, 0, 0);
    let w1 = Window::new(0, 0, 0, 0);
    assert_eq!(intersection2(w0, w1), Window::new(0, 0, 0, 0));
}
