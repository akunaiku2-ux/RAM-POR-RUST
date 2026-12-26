//! Perlindungan kredensial opsional dengan Windows DPAPI (UI-HC-10).
//!
//! Hanya tersedia di Windows; platform lain mengembalikan galat eksplisit
//! (tidak pernah menyimpan kredensial polos). Data DPAPI terikat pengguna
//! Windows saat ini — gagal dekripsi di PC lain diperlakukan sebagai
//! "tidak ada kredensial", bukan kebocoran.

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;

    #[repr(C)]
    struct DataBlob {
        cb_data: u32,
        pb_data: *mut u8,
    }

    #[link(name = "crypt32")]
    extern "system" {
        fn CryptProtectData(
            data_in: *const DataBlob,
            descr: *const u16,
            entropy: *const DataBlob,
            reserve: *const c_void,
            prompt_struct: *const c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
        fn CryptUnprotectData(
            data_in: *const DataBlob,
            descr: *mut *mut u16,
            entropy: *const DataBlob,
            reserve: *const c_void,
            prompt_struct: *const c_void,
            flags: u32,
            data_out: *mut DataBlob,
        ) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn LocalFree(memory: *mut c_void) -> *mut c_void;
    }

    // CRYPTPROTECT_UI_FORBIDDEN — tanpa UI prompt sama sekali.
    const CRYPTPROTECT_UI_FORBIDDEN: u32 = 0x1;

    fn protect_inner(input: &[u8]) -> Result<Vec<u8>, String> {
        let input_blob = DataBlob {
            cb_data: input.len() as u32,
            pb_data: input.as_ptr() as *mut u8,
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        let ok = unsafe {
            CryptProtectData(
                &input_blob,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };
        if ok == 0 || out_blob.pb_data.is_null() {
            return Err("dpapi_protect_failed".to_owned());
        }
        let result = unsafe {
            let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
            slice.to_vec()
        };
        unsafe {
            LocalFree(out_blob.pb_data as *mut c_void);
        }
        Ok(result)
    }

    fn unprotect_inner(input: &[u8]) -> Result<Vec<u8>, String> {
        let input_blob = DataBlob {
            cb_data: input.len() as u32,
            pb_data: input.as_ptr() as *mut u8,
        };
        let mut out_blob = DataBlob {
            cb_data: 0,
            pb_data: std::ptr::null_mut(),
        };
        let mut descr: *mut u16 = std::ptr::null_mut();
        let ok = unsafe {
            CryptUnprotectData(
                &input_blob,
                &mut descr,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out_blob,
            )
        };
        if !descr.is_null() {
            unsafe {
                LocalFree(descr as *mut c_void);
            }
        }
        if ok == 0 || out_blob.pb_data.is_null() {
            return Err("dpapi_unprotect_failed".to_owned());
        }
        let result = unsafe {
            let slice = std::slice::from_raw_parts(out_blob.pb_data, out_blob.cb_data as usize);
            slice.to_vec()
        };
        unsafe {
            LocalFree(out_blob.pb_data as *mut c_void);
        }
        Ok(result)
    }

    pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
        protect_inner(data)
    }

    pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
        unprotect_inner(data)
    }
}

#[cfg(not(windows))]
mod imp {
    pub fn protect(_data: &[u8]) -> Result<Vec<u8>, String> {
        Err("dpapi_not_available".to_owned())
    }

    pub fn unprotect(_data: &[u8]) -> Result<Vec<u8>, String> {
        Err("dpapi_not_available".to_owned())
    }
}

pub use imp::{protect, unprotect};

/// Encode base64 standar kecil (tanpa dependensi baru) untuk berkas DPAPI.
pub fn to_base64(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Decode base64 standar (toleran terhadap whitespace).
pub fn from_base64(text: &str) -> Result<Vec<u8>, String> {
    fn val(c: u8) -> Result<u32, String> {
        match c {
            b'A'..=b'Z' => Ok((c - b'A') as u32),
            b'a'..=b'z' => Ok((c - b'a' + 26) as u32),
            b'0'..=b'9' => Ok((c - b'0' + 52) as u32),
            b'+' => Ok(62),
            b'/' => Ok(63),
            b'=' => Ok(0),
            _ => Err("base64_invalid".to_owned()),
        }
    }
    let bytes: Vec<u8> = text.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if !bytes.len().is_multiple_of(4) {
        return Err("base64_length".to_owned());
    }
    let mut out = Vec::new();
    for chunk in bytes.chunks(4) {
        let mut vals = [0u32; 4];
        for (i, c) in chunk.iter().enumerate() {
            vals[i] = val(*c)?;
        }
        let n = (vals[0] << 18) | (vals[1] << 12) | (vals[2] << 6) | vals[3];
        out.push((n >> 16) as u8);
        if chunk[2] != b'=' {
            out.push((n >> 8) as u8);
        }
        if chunk[3] != b'=' {
            out.push(n as u8);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_roundtrip() {
        for data in [&b""[..], b"a", b"ab", b"abc", b"unimal-one", &[0u8, 255, 128][..]] {
            assert_eq!(from_base64(&to_base64(data)).expect("decode"), data);
        }
    }

    #[cfg(windows)]
    #[test]
    fn dpapi_roundtrip_windows() {
        let protected = protect(b"rahasia-uji").expect("protect");
        assert_ne!(protected, b"rahasia-uji");
        assert_eq!(unprotect(&protected).expect("unprotect"), b"rahasia-uji");
        assert!(unprotect(b"bukan-data-dpapi").is_err());
    }
}
