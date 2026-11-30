//! Cobrança imediata: `PUT /v2/cob/:txid` (escopo `cob.write`).

use std::sync::Arc;

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::auth::EfiOAuth2;

type BoxError = Box<dyn std::error::Error>;

#[derive(Debug, Clone, Serialize)]
pub struct CobCalendario {
    /// Validade da cobrança, em segundos.
    pub expiracao: u32,
}

#[derive(Debug, Clone, Serialize)]
pub struct CobValor {
    /// Ex.: `"10.50"`.
    pub original: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CobRequest {
    pub calendario: CobCalendario,
    pub valor: CobValor,
    /// Chave Pix do recebedor.
    pub chave: String,
    #[serde(rename = "solicitacaoPagador", skip_serializing_if = "Option::is_none")]
    pub solicitacao_pagador: Option<String>,
}

impl CobRequest {
    pub fn new(chave: impl Into<String>, valor_centavos: u32, expiracao_segundos: u32) -> Self {
        Self {
            calendario: CobCalendario {
                expiracao: expiracao_segundos,
            },
            valor: CobValor {
                original: centavos_para_reais(valor_centavos),
            },
            chave: chave.into(),
            solicitacao_pagador: None,
        }
    }

    pub fn com_solicitacao_pagador(mut self, texto: impl Into<String>) -> Self {
        self.solicitacao_pagador = Some(texto.into());
        self
    }
}

/// `150` -> `"1.50"`, `5` -> `"0.05"`.
pub fn centavos_para_reais(centavos: u32) -> String {
    format!("{}.{:02}", centavos / 100, centavos % 100)
}

#[derive(Debug, Clone, Deserialize)]
pub struct CobCriada {
    pub txid: String,
    pub status: String,
    pub location: Option<String>,
    /// Código "copia e cola" (payload do QR Code).
    #[serde(rename = "pixCopiaECola")]
    pub pix_copia_e_cola: Option<String>,
}

pub struct EfiPixCob {
    auth: Arc<EfiOAuth2>,
}

impl EfiPixCob {
    pub fn new(auth: impl Into<Arc<EfiOAuth2>>) -> Self {
        Self { auth: auth.into() }
    }

    /// `PUT /v2/cob/:txid` — cria a cobrança com o `txid` informado
    /// (26 a 35 caracteres `[a-zA-Z0-9]`).
    pub async fn criar(&self, txid: &str, cob: &CobRequest) -> Result<CobCriada, BoxError> {
        let path = format!("/v2/cob/{txid}");
        let resp = self
            .auth
            .request(Method::PUT, &path, &[], Some(cob))
            .await?;
        Ok(resp.json::<CobCriada>().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn converte_centavos_para_reais() {
        assert_eq!(centavos_para_reais(5), "0.05");
        assert_eq!(centavos_para_reais(150), "1.50");
        assert_eq!(centavos_para_reais(1000), "10.00");
        assert_eq!(centavos_para_reais(0), "0.00");
    }

    #[test]
    fn serializa_cob_request() {
        let cob = CobRequest::new("chave", 1250, 600).com_solicitacao_pagador("Foto");
        assert_eq!(
            serde_json::to_value(cob).unwrap(),
            json!({
                "calendario": { "expiracao": 600 },
                "valor": { "original": "12.50" },
                "chave": "chave",
                "solicitacaoPagador": "Foto"
            })
        );
    }

    #[test]
    fn serializa_cob_request_sem_solicitacao() {
        let v = serde_json::to_value(CobRequest::new("c", 100, 60)).unwrap();
        assert!(v.get("solicitacaoPagador").is_none());
    }

    #[test]
    fn desserializa_cob_criada() {
        let raw = json!({
            "txid": "abc",
            "status": "ATIVA",
            "location": "pix.example/qr/v2/x",
            "pixCopiaECola": "000201...",
            "valor": { "original": "1.00" }
        });
        let c: CobCriada = serde_json::from_value(raw).unwrap();
        assert_eq!(c.status, "ATIVA");
        assert_eq!(c.pix_copia_e_cola.as_deref(), Some("000201..."));
    }
}
