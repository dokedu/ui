use gpui_kit::{App, Result, Task, TestAppContext};

/// Finish the asynchronous window open after releasing the app borrow.
pub fn open<T: 'static>(cx: &mut TestAppContext, start: impl FnOnce(&mut App) -> Task<Result<T>>) -> T {
    let task = cx.update(start);
    cx.run_until_parked();
    cx.foreground_executor().block_on(task).expect("test window")
}
