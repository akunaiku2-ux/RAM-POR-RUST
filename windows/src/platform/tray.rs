//! Ikon tray Windows (Shell_NotifyIconW) pada thread pesan tersendiri.
//!
//! Jendela pesan dibuat dengan `HWND_MESSAGE`; klik ganda dan menu konteks
//! mengirim [`TrayCmd`] melalui channel ke loop egui (dipolling tiap frame).
//! Di luar Windows, `spawn` adalah no-op yang mengembalikan `None`.

use std::sync::mpsc::Sender;

/// Perintah dari tray ke loop utama.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayCmd {
    /// Tampilkan kembali jendela utama.
    Restore,
    /// Keluar dari aplikasi.
    Exit,
}

#[cfg(windows)]
mod imp {
    use super::TrayCmd;
    use std::ffi::c_void;
    use std::sync::mpsc::Sender;
    use std::sync::{Mutex, OnceLock};

    type Hwnd = *mut c_void;
    type HInstance = *mut c_void;
    type WndProc = extern "system" fn(Hwnd, u32, usize, isize) -> isize;

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        wnd_proc: Option<WndProc>,
        cls_extra: i32,
        wnd_extra: i32,
        instance: HInstance,
        icon: *mut c_void,
        cursor: *mut c_void,
        background: *mut c_void,
        menu_name: *const u16,
        class_name: *const u16,
        icon_small: *mut c_void,
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt: Point,
        private: u32,
    }

    #[repr(C)]
    struct NotifyIconDataW {
        cb_size: u32,
        hwnd: Hwnd,
        uid: u32,
        flags: u32,
        callback_message: u32,
        icon: *mut c_void,
        tip: [u16; 128],
        state: u32,
        state_mask: u32,
        info: [u16; 256],
        version: u32,
        info_title: [u16; 64],
        info_flags: u32,
        guid: [u8; 16],
        balloon_icon: *mut c_void,
    }

    const WM_DESTROY: u32 = 0x0002;
    const WM_USER: u32 = 0x0400;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    const WM_RBUTTONUP: u32 = 0x0205;
    const TRAY_CALLBACK: u32 = WM_USER + 1;
    const TRAY_MENU_CMD: u32 = WM_USER + 2;
    const NIM_ADD: u32 = 0;
    const NIM_DELETE: u32 = 2;
    const NIF_MESSAGE: u32 = 0x0000_0001;
    const NIF_ICON: u32 = 0x0000_0002;
    const NIF_TIP: u32 = 0x0000_0004;
    const MF_STRING: u32 = 0;
    const MF_SEPARATOR: u32 = 0x0800;
    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const ID_TRAY_RESTORE: usize = 1;
    const ID_TRAY_EXIT: usize = 2;

    static SENDER: OnceLock<Mutex<Sender<TrayCmd>>> = OnceLock::new();

    fn send(cmd: TrayCmd) {
        if let Some(sender) = SENDER.get() {
            if let Ok(sender) = sender.lock() {
                let _ = sender.send(cmd);
            }
        }
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(wnd_class: *const WndClassExW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            parent: Hwnd,
            menu: *mut c_void,
            instance: HInstance,
            param: *const c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn PostQuitMessage(exit_code: i32);
        fn LoadIconW(instance: HInstance, icon_name: *const u16) -> *mut c_void;
        fn GetModuleHandleW(module_name: *const u16) -> HInstance;
        fn CreatePopupMenu() -> *mut c_void;
        fn AppendMenuW(menu: *mut c_void, flags: u32, item: usize, text: *const u16) -> i32;
        fn TrackPopupMenu(
            menu: *mut c_void,
            flags: u32,
            x: i32,
            y: i32,
            reserved: i32,
            hwnd: Hwnd,
            rect: *const c_void,
        ) -> i32;
        fn DestroyMenu(menu: *mut c_void) -> i32;
        fn GetCursorPos(point: *mut Point) -> i32;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        fn Shell_NotifyIconW(op: u32, data: *mut NotifyIconDataW) -> i32;
    }

    extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
        match msg {
            WM_DESTROY => {
                unsafe { PostQuitMessage(0) };
                0
            }
            TRAY_MENU_CMD => {
                // Perintah menu tray (diposting dari menu konteks).
                match wparam {
                    ID_TRAY_RESTORE => send(TrayCmd::Restore),
                    ID_TRAY_EXIT => send(TrayCmd::Exit),
                    _ => {}
                }
                0
            }
            TRAY_CALLBACK => {
                let mouse = (lparam & 0xFFFF) as u32;
                if mouse == WM_LBUTTONDBLCLK {
                    send(TrayCmd::Restore);
                } else if mouse == WM_RBUTTONUP {
                    show_context_menu(hwnd);
                }
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
        }
    }

    fn show_context_menu(hwnd: Hwnd) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let restore: Vec<u16> = "Tampilkan Unimal One\0".encode_utf16().collect();
            let exit: Vec<u16> = "Keluar\0".encode_utf16().collect();
            AppendMenuW(menu, MF_STRING, ID_TRAY_RESTORE, restore.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(menu, MF_STRING, ID_TRAY_EXIT, exit.as_ptr());
            let mut pt = Point { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            let choice = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                0,
                hwnd,
                std::ptr::null(),
            );
            // TrackPopupMenu dengan ID menu mengembalikan ID yang dipilih;
            // kami post sebagai TRAY_MENU_CMD agar pemrosesan tetap di wnd_proc.
            if choice == ID_TRAY_RESTORE as i32 || choice == ID_TRAY_EXIT as i32 {
                PostMessageW(hwnd, TRAY_MENU_CMD, choice as usize, 0);
            }
            DestroyMenu(menu);
        }
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Menjalankan thread tray; mengembalikan `false` bila gagal dibuat.
    pub fn spawn(sender: Sender<TrayCmd>) -> bool {
        let _ = SENDER.set(Mutex::new(sender));
        std::thread::Builder::new()
            .name("unimal-tray".to_owned())
            .spawn(run_thread)
            .is_ok()
    }

    fn run_thread() {
        unsafe {
            let instance = GetModuleHandleW(std::ptr::null());
            let class_name = wide("UnimalOneTrayWindow");
            let mut wc: WndClassExW = std::mem::zeroed();
            wc.cb_size = std::mem::size_of::<WndClassExW>() as u32;
            wc.wnd_proc = Some(wnd_proc);
            wc.instance = instance;
            wc.class_name = class_name.as_ptr();
            let atom = RegisterClassExW(&wc);
            if atom == 0 {
                return;
            }
            // HWND_MESSAGE = (HWND)-3 : jendela pesan tersembunyi.
            let message_parent = (-3isize) as Hwnd;
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                class_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                message_parent,
                std::ptr::null_mut(),
                instance,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return;
            }
            let mut data: NotifyIconDataW = std::mem::zeroed();
            data.cb_size = std::mem::size_of::<NotifyIconDataW>() as u32;
            data.hwnd = hwnd;
            data.uid = 1;
            data.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            data.callback_message = TRAY_CALLBACK;
            data.icon = LoadIconW(std::ptr::null_mut(), 32512usize as *const u16);
            let tip = wide("Unimal One — Pendamping Mahasiswa");
            for (slot, ch) in data.tip.iter_mut().zip(tip.iter()) {
                *slot = *ch;
            }
            Shell_NotifyIconW(NIM_ADD, &mut data);
            let mut msg: Msg = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            Shell_NotifyIconW(NIM_DELETE, &mut data);
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::TrayCmd;
    use std::sync::mpsc::Sender;

    pub fn spawn(_sender: Sender<TrayCmd>) -> bool {
        false
    }
}

pub use imp::spawn;
