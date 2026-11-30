//! Cobrança imediata (cob) com split: `/v2/gn/split/cob/:txid`.
//!
//! A cobrança em si é criada com `PUT /v2/cob/:txid` (escopo `cob.write`).

use reqwest::Method;

use super::{models::*, BoxError, EfiSplit};

impl EfiSplit {
    /// `PUT /v2/gn/split/cob/:txid/vinculo/:splitConfigId` (204).
    /// Escopo: `gn.split.write`.
    pub async fn vincular_cob(&self, txid: &str, split_config_id: &str) -> Result<(), BoxError> {
        let path = format!("/v2/gn/split/cob/{txid}/vinculo/{split_config_id}");
        self.execute(Method::PUT, &path, &[], None::<&()>).await?;
        Ok(())
    }

    /// `GET /v2/gn/split/cob/:txid`. Escopo: `gn.split.read`.
    pub async fn consultar_cob(&self, txid: &str) -> Result<CobrancaSplit, BoxError> {
        let path = format!("/v2/gn/split/cob/{txid}");
        let resp = self.execute(Method::GET, &path, &[], None::<&()>).await?;
        Ok(resp.json::<CobrancaSplit>().await?)
    }

    /// `DELETE /v2/gn/split/cob/:txid/vinculo`. Escopo: `gn.split.write`.
    pub async fn desvincular_cob(&self, txid: &str) -> Result<(), BoxError> {
        let path = format!("/v2/gn/split/cob/{txid}/vinculo");
        self.execute(Method::DELETE, &path, &[], None::<&()>).await?;
        Ok(())
    }
}
