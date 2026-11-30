use std::sync::Arc;

use crate::{
    auth::EfiOAuth2, constants::EFI_IP, pix::cob::EfiPixCob, pix::webhook::EfiPixWebhook,
    split::EfiSplit,
};
use axum::http::HeaderMap;

pub struct Efi {
    pub pix_cob: EfiPixCob,
    pub pix_webhook: EfiPixWebhook,
    pub split: EfiSplit,
}

impl Efi {
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        cert_pem_path: impl Into<String>,
        production: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        // Um único EfiOAuth2 compartilhado: o cache do token vale para todos os módulos.
        let auth = Arc::new(EfiOAuth2::new(
            client_id,
            client_secret,
            cert_pem_path,
            production,
        )?);

        Ok(Self {
            pix_cob: EfiPixCob::new(Arc::clone(&auth)),
            pix_webhook: EfiPixWebhook::new(Arc::clone(&auth)),
            split: EfiSplit::new(auth),
        })
    }

    pub fn is_a_valid_ip(headers: &HeaderMap) -> (bool, String) {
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
