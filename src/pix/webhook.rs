use serde::{Deserialize, Serialize};

use std::sync::Arc;

use crate::auth::EfiOAuth2;

// ─── Modelos de resposta da API ───────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct WebhookInfo {
    #[serde(rename = "webhookUrl")]
    pub webhook_url: String,
    pub chave: Option<String>, // ausente no webhookrec/webhookcobr
    pub criacao: String,
}

#[derive(Debug, Deserialize)]
pub struct Paginacao {
    #[serde(rename = "paginaAtual")]
    pub pagina_atual: u32,
    #[serde(rename = "itensPorPagina")]
    pub itens_por_pagina: u32,
    #[serde(rename = "quantidadeDePaginas")]
    pub quantidade_de_paginas: u32,
    #[serde(rename = "quantidadeTotalDeItens")]
    pub quantidade_total_de_itens: u32,
}

#[derive(Debug, Deserialize)]
pub struct ParametrosListagem {
    pub inicio: String,
    pub fim: String,
    pub paginacao: Paginacao,
}

#[derive(Debug, Deserialize)]
pub struct ListaWebhooks {
    pub parametros: ParametrosListagem,
    pub webhooks: Vec<WebhookInfo>,
}

// ─── Modelos de Callback (notificações recebidas) ────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ContaBanco {
    #[serde(rename = "codigoBanco")]
    pub codigo_banco: String,
    pub agencia: Option<String>,
    pub conta: Option<String>,
    #[serde(rename = "tipoConta")]
    pub tipo_conta: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Pagador {
    pub nome: Option<String>,
    pub cpf: Option<String>,
    pub cnpj: Option<String>,
    #[serde(rename = "codigoBanco")]
    pub codigo_banco: Option<String>,
    #[serde(rename = "contaBanco")]
    pub conta_banco: Option<ContaBanco>,
}

#[derive(Debug, Deserialize)]
pub struct ErroPix {
    pub codigo: String,
    pub origem: String,
    pub motivo: String,
}

#[derive(Debug, Deserialize)]
pub struct SplitInfo {
    pub id: String,
    pub revisao: u32,
}

#[derive(Debug, Deserialize)]
pub struct GnExtras {
    pub pagador: Option<Pagador>,
    pub favorecido: Option<Pagador>,
    pub tarifa: Option<String>,
    pub split: Option<SplitInfo>,
    #[serde(rename = "idEnvio")]
    pub id_envio: Option<String>,
    pub erro: Option<ErroPix>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HorarioDevolucao {
    pub solicitacao: Option<String>,
    pub liquidacao: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Devolucao {
    pub id: String,
    #[serde(rename = "rtrId")]
    pub rtr_id: String,
    pub valor: String,
    pub natureza: Option<String>,
    pub horario: Option<HorarioDevolucao>,
    pub status: String, // DEVOLVIDO | NAO_REALIZADO
    pub motivo: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum TipoPix {
    Solicitacao,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StatusPix {
    Realizado,
    NaoRealizado,
}

#[derive(Debug, Deserialize)]
pub struct PixCallback {
    #[serde(rename = "endToEndId")]
    pub end_to_end_id: String,
    pub txid: Option<String>,
    pub chave: Option<String>,
    pub tipo: Option<TipoPix>,
    pub status: Option<StatusPix>,
    pub valor: String,
    pub horario: Option<String>,
    #[serde(rename = "infoPagador")]
    pub info_pagador: Option<String>,
    pub devolucoes: Option<Vec<Devolucao>>,
    #[serde(rename = "gnExtras")]
    pub gn_extras: Option<GnExtras>,
}

#[derive(Debug, Deserialize)]
pub struct PixCallbackPayload {
    pub pix: Vec<PixCallback>,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum EfiWebhookPayload {
    Teste {
        evento: String,
        data_criacao: String,
    },
    Pix(PixCallbackPayload),
}

// ─── Pix Automático: recorrências ────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct AtualizacaoStatus {
    pub status: String,
    pub data: String,
}

#[derive(Debug, Deserialize)]
pub struct DadosJornada {
    pub txid: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Ativacao {
    #[serde(rename = "tipoJornada")]
    pub tipo_jornada: String,
    #[serde(rename = "dadosJornada")]
    pub dados_jornada: DadosJornada,
}

#[derive(Debug, Deserialize)]
pub struct RecorrenciaCallback {
    #[serde(rename = "idRec")]
    pub id_rec: String,
    pub status: String,
    pub atualizacao: Vec<AtualizacaoStatus>,
    pub ativacao: Option<Ativacao>,
}

#[derive(Debug, Deserialize)]
pub struct RecorrenciaCallbackPayload {
    pub recs: Vec<RecorrenciaCallback>,
}

// ─── Pix Automático: cobranças recorrentes ───────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct Tentativa {
    #[serde(rename = "dataLiquidacao")]
    pub data_liquidacao: String,
    pub tipo: String,
    pub status: String,
    #[serde(rename = "endToEndId")]
    pub end_to_end_id: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CobrancaRecorrenteCallback {
    #[serde(rename = "idRec")]
    pub id_rec: String,
    pub txid: Option<String>,
    pub status: String,
    pub atualizacao: Vec<AtualizacaoStatus>,
    pub tentativas: Option<Vec<Tentativa>>,
}

#[derive(Debug, Deserialize)]
pub struct CobrancaRecorrenteCallbackPayload {
    pub cobsr: Vec<CobrancaRecorrenteCallback>,
}

// ─── Struct principal ─────────────────────────────────────────────────────────

pub struct EfiPixWebhook {
    auth: Arc<EfiOAuth2>,
}

impl EfiPixWebhook {
    /// Aceita `EfiOAuth2` ou `Arc<EfiOAuth2>` (compartilhado com os outros módulos).
    pub fn new(auth: impl Into<Arc<EfiOAuth2>>) -> Self {
        Self { auth: auth.into() }
    }

    // ── PUT /v2/webhook/:chave ────────────────────────────────────────────────
    pub async fn configurar(
        &self,
        chave_pix: impl Into<String>,
        webhook_url: impl Into<String>,
        skip_mtls: bool,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhook/{}", self.auth.base_url(), chave_pix.into());

        let response = self
            .auth
            .http_client()
            .put(&url)
            .bearer_auth(&token)
            .header("x-skip-mtls-checking", skip_mtls.to_string())
            .json(&serde_json::json!({ "webhookUrl": webhook_url.into() }))
            .send()
            .await?;

        // mostra o erro completo da Efí
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await?;
            return Err(format!("Erro {status}: {body}").into());
        }

        Ok(())
    }

    // ── GET /v2/webhook/:chave ────────────────────────────────────────────────
    pub async fn consultar(
        &self,
        chave_pix: &str,
    ) -> Result<WebhookInfo, Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhook/{}", self.auth.base_url(), chave_pix);

        let info = self
            .auth
            .http_client()
            .get(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .error_for_status()?
            .json::<WebhookInfo>()
            .await?;

        Ok(info)
    }

    // ── GET /v2/webhook?inicio=...&fim=... ────────────────────────────────────
    pub async fn listar(
        &self,
        inicio: &str,
        fim: &str,
    ) -> Result<ListaWebhooks, Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhook", self.auth.base_url());

        let params: &[(&str, &str)] = &[("inicio", inicio), ("fim", fim)];

        let lista = self
            .auth
            .http_client()
            .get(&url)
            .bearer_auth(&token)
            .query(params)
            .send()
            .await?
            .error_for_status()?
            .json::<ListaWebhooks>()
            .await?;

        Ok(lista)
    }

    // ── DELETE /v2/webhook/:chave ─────────────────────────────────────────────
    pub async fn cancelar(&self, chave_pix: &str) -> Result<(), Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhook/{}", self.auth.base_url(), chave_pix);

        self.auth
            .http_client()
            .delete(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    // ── POST /v2/gn/webhook/reenviar ──────────────────────────────────────────
    pub async fn reenviar(
        &self,
        tipo: TipoReenvio,
        e2eids: Vec<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/gn/webhook/reenviar", self.auth.base_url());

        self.auth
            .http_client()
            .post(&url)
            .bearer_auth(&token)
            .json(&serde_json::json!({
                "tipo": tipo.as_str(),
                "e2eids": e2eids,
            }))
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    // ── Pix Automático: PUT /v2/webhookrec ────────────────────────────────────
    pub async fn configurar_rec(
        &self,
        webhook_url: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhookrec", self.auth.base_url());

        self.auth
            .http_client()
            .put(&url)
            .bearer_auth(&token)
            .json(&serde_json::json!({ "webhookUrl": webhook_url }))
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    // ── Pix Automático: GET /v2/webhookrec ────────────────────────────────────
    pub async fn consultar_rec(&self) -> Result<WebhookInfo, Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhookrec", self.auth.base_url());

        Ok(self
            .auth
            .http_client()
            .get(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .error_for_status()?
            .json::<WebhookInfo>()
            .await?)
    }

    // ── Pix Automático: DELETE /v2/webhookrec ─────────────────────────────────
    pub async fn cancelar_rec(&self) -> Result<(), Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhookrec", self.auth.base_url());

        self.auth
            .http_client()
            .delete(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    // ── Cobrança recorrente: PUT /v2/webhookcobr ──────────────────────────────
    pub async fn configurar_cobr(
        &self,
        webhook_url: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhookcobr", self.auth.base_url());

        self.auth
            .http_client()
            .put(&url)
            .bearer_auth(&token)
            .json(&serde_json::json!({ "webhookUrl": webhook_url }))
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }

    // ── Cobrança recorrente: GET /v2/webhookcobr ──────────────────────────────
    pub async fn consultar_cobr(&self) -> Result<WebhookInfo, Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhookcobr", self.auth.base_url());

        Ok(self
            .auth
            .http_client()
            .get(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .error_for_status()?
            .json::<WebhookInfo>()
            .await?)
    }

    // ── Cobrança recorrente: DELETE /v2/webhookcobr ───────────────────────────
    pub async fn cancelar_cobr(&self) -> Result<(), Box<dyn std::error::Error>> {
        let token = self.auth.access_token().await?;
        let url = format!("{}/v2/webhookcobr", self.auth.base_url());

        self.auth
            .http_client()
            .delete(&url)
            .bearer_auth(&token)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }
}

// ─── Enum para tipo de reenvio ────────────────────────────────────────────────

#[derive(Debug)]
pub enum TipoReenvio {
    PixRecebido,
    PixEnviado,
    DevolucaoRecebida,
    DevolucaoEnviada,
}

impl TipoReenvio {
    fn as_str(&self) -> &'static str {
        match self {
            Self::PixRecebido => "PIX_RECEBIDO",
            Self::PixEnviado => "PIX_ENVIADO",
            Self::DevolucaoRecebida => "DEVOLUCAO_RECEBIDA",
            Self::DevolucaoEnviada => "DEVOLUCAO_ENVIADA",
        }
    }
}
