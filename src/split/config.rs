//! Configuração do split: `/v2/gn/split/config`.

use reqwest::Method;

use super::{models::*, BoxError, EfiSplit};

impl EfiSplit {
    /// `POST /v2/gn/split/config` — a Efí gera o `id` da configuração.
    /// Escopo: `gn.split.write`.
    pub async fn criar_config(&self, config: &SplitConfigRequest) -> Result<SplitConfig, BoxError> {
        config.validate()?;

        let resp = self
            .execute(Method::POST, "/v2/gn/split/config", &[], Some(config))
            .await?;

        Ok(resp.json::<SplitConfig>().await?)
    }

    /// `PUT /v2/gn/split/config/:id` — cria com `id` próprio, ou atualiza
    /// (nova revisão) se o `id` já existir. Escopo: `gn.split.write`.
    pub async fn criar_ou_atualizar_config(
        &self,
        id: &str,
        config: &SplitConfigRequest,
    ) -> Result<SplitConfig, BoxError> {
        config.validate()?;

        let path = format!("/v2/gn/split/config/{id}");
        let resp = self.execute(Method::PUT, &path, &[], Some(config)).await?;

        Ok(resp.json::<SplitConfig>().await?)
    }

    /// `GET /v2/gn/split/config/:id[?revisao=N]` — sem `revisao` retorna a mais
    /// recente. Escopo: `gn.split.read`.
    pub async fn consultar_config(
        &self,
        id: &str,
        revisao: Option<u32>,
    ) -> Result<SplitConfig, BoxError> {
        let path = format!("/v2/gn/split/config/{id}");
        let query: Vec<(&str, String)> = revisao
            .map(|r| vec![("revisao", r.to_string())])
            .unwrap_or_default();

        let resp = self
            .execute(Method::GET, &path, &query, None::<&()>)
            .await?;

        Ok(resp.json::<SplitConfig>().await?)
    }
}
