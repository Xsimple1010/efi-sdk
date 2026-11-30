use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

#[derive(Debug, Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: u64,
    pub scope: String,
}

#[derive(Debug)]
struct CachedToken {
    access_token: String,
    expires_at: Instant,
}

pub struct EfiOAuth2 {
    client_id: String,
    client_secret: String,
    base_url: String,
    client: Client,
    cached_token: Mutex<Option<CachedToken>>,
}

impl EfiOAuth2 {
    /// Cria uma nova instância carregando o certificado .p12
    pub fn new(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
        cert_pem_path: impl Into<String>,
        production: bool,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let cert_pem = std::fs::read(cert_pem_path.into())?;
        let identity = reqwest::Identity::from_pem(&cert_pem)?;

        let client = Client::builder().identity(identity).build()?;

        let base_url = if production {
            "https://pix.api.efipay.com.br".to_string()
        } else {
            "https://pix-h.api.efipay.com.br".to_string()
        };

        Ok(Self {
            client_id: client_id.into(),
            client_secret: client_secret.into(),
            base_url,
            client,
            cached_token: Mutex::new(None),
        })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Retorna um token válido, renovando automaticamente se expirado
    pub async fn access_token(&self) -> Result<String, Box<dyn std::error::Error>> {
        let mut cache = self.cached_token.lock().await;

        // Verifica se o token ainda é válido (com 60s de margem)
        if let Some(ref token) = *cache {
            if token.expires_at > Instant::now() + Duration::from_secs(60) {
                return Ok(token.access_token.clone());
            }
        }

        // Busca novo token
        let token = self.fetch_token().await?;
        let expires_at = Instant::now() + Duration::from_secs(token.expires_in);

        let access_token = token.access_token.clone();
        *cache = Some(CachedToken {
            access_token: token.access_token,
            expires_at,
        });

        Ok(access_token)
    }

    async fn fetch_token(&self) -> Result<TokenResponse, Box<dyn std::error::Error>> {
        let response = self
            .client
            .post(format!("{}/oauth/token", self.base_url))
            .basic_auth(&self.client_id, Some(&self.client_secret))
            .header("Content-Type", "application/json")
            .body(r#"{"grant_type":"client_credentials"}"#)
            .send()
            .await?
            .error_for_status()?
            .json::<TokenResponse>()
            .await?;

        Ok(response)
    }

    /// Requisição autenticada (Bearer) reaproveitada pelos módulos do SDK.
    /// Em status != 2xx devolve o corpo completo do erro da Efí.
    pub(crate) async fn request<B: Serialize + ?Sized>(
        &self,
        method: reqwest::Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&B>,
    ) -> Result<reqwest::Response, Box<dyn std::error::Error>> {
        let token = self.access_token().await?;
        let url = format!("{}{}", self.base_url, path);

        let mut req = self.client.request(method, &url).bearer_auth(&token);
        if !query.is_empty() {
            req = req.query(query);
        }
        if let Some(body) = body {
            req = req.json(body);
        }

        let response = req.send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(format!("Erro {status}: {body}").into());
        }

        Ok(response)
    }

    /// Retorna o client HTTP configurado com o certificado (para reuso em outras chamadas)
    pub fn http_client(&self) -> &Client {
        &self.client
    }
}
