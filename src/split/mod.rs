//! Split de pagamento Pix (Efí).
//!
//! Organização por funcionalidade:
//! - [`config`]: configuração do split (`/v2/gn/split/config`)
//! - [`cob`]: cobrança imediata + split (`/v2/gn/split/cob`)
//! - [`cobv`]: cobrança com vencimento + split (`/v2/gn/split/cobv`)
//! - [`devolucao`]: devolução de Pix com split (`/v2/gn/split/pix`)
//!
//! A criação da cobrança em si (`PUT /v2/cob/:txid` e `PUT /v2/cobv/:txid`)
//! continua sendo feita pelo módulo de cobranças Pix.

mod cob;
mod cobv;
mod config;
mod devolucao;
pub mod models;

use std::sync::Arc;

use reqwest::{Method, Response};
use serde::Serialize;

use crate::auth::EfiOAuth2;

pub use models::*;

type BoxError = Box<dyn std::error::Error>;

pub struct EfiSplit {
    auth: Arc<EfiOAuth2>,
}

impl EfiSplit {
    /// Aceita `EfiOAuth2` ou `Arc<EfiOAuth2>`.
    pub fn new(auth: impl Into<Arc<EfiOAuth2>>) -> Self {
        Self { auth: auth.into() }
    }

    /// Executa a requisição autenticada. Em status != 2xx devolve
    /// o corpo completo do erro da Efí.
    async fn execute<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&B>,
    ) -> Result<Response, BoxError> {
        self.auth.request(method, path, query, body).await
    }
}

#[cfg(test)]
mod tests;
