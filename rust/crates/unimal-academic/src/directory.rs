//! Direktori layanan resmi kampus (hanya tautan, tidak mengirim data).

use unimal_model::CampusLink;

/// Tanggal verifikasi skema layanan.
pub const VERIFIED_ON: &str = "2026-12-25";

/// Daftar tautan resmi.
#[must_use]
pub fn campus_links() -> Vec<CampusLink> {
    vec![
        link(
            "https://rama.unimal.ac.id/",
            "RAMA",
            "Repositori karya ilmiah mahasiswa Unimal",
            Some(true),
        ),
        link(
            "https://rama.unimal.ac.id/cgi/users/home",
            "Login RAMA",
            "Area pengguna EPrints",
            Some(true),
        ),
        link(
            "http://portal.unimal.ac.id/",
            "Portal Akademik",
            "KRS, KHS, dan jadwal perkuliahan",
            Some(false),
        ),
        link(
            "https://elearning.unimal.ac.id/",
            "E-Learning",
            "Pembelajaran daring",
            None,
        ),
        link(
            "https://library.unimal.ac.id/",
            "Perpustakaan",
            "Layanan perpustakaan kampus",
            None,
        ),
        link(
            "https://simail.unimal.ac.id/",
            "SIMAIL",
            "Layanan surel kampus",
            None,
        ),
        link(
            "https://mail.unimal.ac.id/",
            "Mail",
            "Surel kampus",
            None,
        ),
        link(
            "https://ukt.unimal.ac.id/",
            "UKT",
            "Informasi uang kuliah tunggal",
            None,
        ),
        link(
            "https://pumaba.unimal.ac.id/",
            "PUMABA",
            "Penerimaan mahasiswa baru",
            None,
        ),
    ]
}

fn link(url: &str, label: &str, description: &str, supports_https: Option<bool>) -> CampusLink {
    CampusLink {
        url: url.to_owned(),
        label: label.to_owned(),
        description: description.to_owned(),
        supports_https,
        verified_on: VERIFIED_ON.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn directory_has_expected_entries() {
        let links = campus_links();
        assert_eq!(links.len(), 9);
        assert!(links.iter().any(|link| link.label == "RAMA"));
        assert!(links.iter().any(|link| link.label == "Portal Akademik"));
        for link in &links {
            assert!(link.url.starts_with("http"));
            assert_eq!(link.verified_on, VERIFIED_ON);
        }
    }

    #[test]
    fn portal_is_documented_as_http_only() {
        let portal = campus_links()
            .into_iter()
            .find(|link| link.label == "Portal Akademik")
            .expect("portal");
        assert_eq!(portal.supports_https, Some(false));
        assert!(portal.url.starts_with("http://"));
    }
}
