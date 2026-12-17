use crate::bridge::MenuActionQueue;
use std::sync::OnceLock;

#[cfg(target_os = "macos")]
static MENU_ACTIONS: OnceLock<MenuActionQueue> = OnceLock::new();

#[cfg(target_os = "macos")]
extern "C" fn dispatch(action: *const std::ffi::c_char) {
    if action.is_null() {
        return;
    }
    if let (Some(queue), Ok(action)) = (
        MENU_ACTIONS.get(),
        unsafe { std::ffi::CStr::from_ptr(action) }.to_str(),
    ) {
        queue.push(action.into());
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn alloy_menu_preview_install(
        actions: *const *const std::ffi::c_char,
        count: usize,
        callback: extern "C" fn(*const std::ffi::c_char),
    );
}

pub fn install(queue: &MenuActionQueue) {
    #[cfg(target_os = "macos")]
    {
        let _ = MENU_ACTIONS.set(queue.clone());
        let actions = alloy::themes::MENU_ITEMS
            .iter()
            .map(|item| std::ffi::CString::new(format!("{}_preview", item.action)).unwrap())
            .collect::<Vec<_>>();
        let pointers = actions
            .iter()
            .map(|action| action.as_ptr())
            .collect::<Vec<_>>();
        unsafe {
            alloy_menu_preview_install(pointers.as_ptr(), pointers.len(), dispatch);
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = queue;
}
