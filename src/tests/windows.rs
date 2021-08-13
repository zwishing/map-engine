use crate::windows::{intersection, Window};

#[async_std::test]
async fn test_intersection() {
    let win1 = Window::new(0, 1, 256, 256);
    let win2 = Window::new(200, 201, 256, 256);
    let inter = intersection(&[win1, win2]);
    assert_eq!(inter, Some(Window::new(200, 201, 56, 56)));
}

#[async_std::test]
async fn test_no_intersection() {
    let win1 = Window::new(0, 0, 256, 256);
    let win2 = Window::new(256, 256, 256, 256);
    let inter = intersection(&[win1, win2]);
    assert_eq!(inter, None);
}
