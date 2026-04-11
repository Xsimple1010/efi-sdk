use crate::{auth2::EfiOAuth2, constants::EFI_IP, pix_webhook::EfiPixWebhook};
use axum::http::HeaderMap;

pub struct Efi {
    pub pix_webhook: EfiPixWebhook,
}

impl Efi {
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        cert_pem_path: impl Into<String>,
        production: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let auth = EfiOAuth2::new(client_id, client_secret, cert_pem_path, production)?;
        let pix_webhook = EfiPixWebhook::new(auth);

        Ok(Self { pix_webhook })
    }

    pub fn is_a_valid_if(headers: &HeaderMap) -> (bool, String) {
        if let Some(forwarded) = headers.get("x-forwarded-for") {
            if let Ok(ips) = forwarded.to_str() {
                let ip = ips
                    .split(',')
                    .map(str::trim)
                    .next()
                    .unwrap_or("")
                    .to_string();
                return (ip == EFI_IP, ip);
            }
        }
        (false, String::new())
    }
}
