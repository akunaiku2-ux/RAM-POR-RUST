//! Single-instance Windows via mutex bernama (kernel32).
//! Instance kedua langsung sadar dan keluar tanpa membuka engine kedua
//! (menghindari `engine lain sudah memakai direktori ini`).

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(
            attrs: *const c_void,
            initial_owner: i32,
            name: *const u16,
        ) -> *mut c_void;
        fn GetLastError() -> u32;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn ReleaseMutex(handle: *mut c_void) -> i32;
    }

    const ERROR_ALREADY_EXISTS: u32 = 183;

    /// Pegangan mutex single-instance; dilepas saat drop.
    pub struct SingleInstance {
        handle: *mut c_void,
    }

    // HANDLE hanya disentuh thread pemilik; aman dipindah sebagai token kepemilikan.
    unsafe impl Send for SingleInstance {}
    unsafe impl Sync for SingleInstance {}

    impl SingleInstance {
        /// Mengambil mutex `Local\UnimalOne.SingleInstance`.
        /// Mengembalikan `None` bila instance lain sudah berjalan.
        pub fn acquire() -> Option<Self> {
            let name: Vec<u16> = "Local\\UnimalOne.SingleInstance\0"
                .encode_utf16()
                .collect();
            let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
            if handle.is_null() {
                // Gagal total: anggap sudah ada instance (fail-safe).
                return None;
            }
            let already = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
            if already {
                unsafe {
                    CloseHandle(handle);
                }
                return None;
            }
            Some(Self { handle })
        }
    }

    impl Drop for SingleInstance {
        fn drop(&mut self) {
            unsafe {
                ReleaseMutex(self.handle);
                CloseHandle(self.handle);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    /// Di luar Windows tidak ada pemeriksaan (target resmi hanya Windows).
    pub struct SingleInstance;

    impl SingleInstance {
        pub fn acquire() -> Option<Self> {
            Some(Self)
        }
    }
}

pub use imp::SingleInstance;
