pub mod auth;
mod constants;
mod efi;
pub mod pix;
pub mod split;

pub use efi::Efi;

// Aliases para manter compatibilidade com os caminhos antigos
// (`efi::auth2::...` e `efi::pix_webhook::...`).
pub use auth as auth2;
pub use pix::webhook as pix_webhook;
