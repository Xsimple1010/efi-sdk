//! Cobrança com vencimento (cobv) com split: `/v2/gn/split/cobv/:txid`.
//!
//! A cobrança em si é criada com `PUT /v2/cobv/:txid` (escopo `cob.write`).

use reqwest::Method;

use super::{models::*, BoxError, EfiSplit};

impl EfiSplit {
    /// `PUT /v2/gn/split/cobv/:txid/vinculo/:splitConfigId`.
    /// Escopo: `gn.split.write`.
    pub async fn vincular_cobv(&self, txid: &str, split_config_id: &str) -> Result<(), BoxError> {
        let path = format!("/v2/gn/split/cobv/{txid}/vinculo/{split_config_id}");
        self.execute(Method::PUT, &path, &[], None::<&()>).await?;
        Ok(())
    }

    /// `GET /v2/gn/split/cobv/:txid`. Escopo: `gn.split.read`.
    pub async fn consultar_cobv(&self, txid: &str) -> Result<CobrancaSplit, BoxError> {
        let path = format!("/v2/gn/split/cobv/{txid}");
        let resp = self.execute(Method::GET, &path, &[], None::<&()>).await?;
        Ok(resp.json::<CobrancaSplit>().await?)
    }

    /// `DELETE /v2/gn/split/cobv/:txid/vinculo`. Escopo: `gn.split.write`.
    pub async fn desvincular_cobv(&self, txid: &str) -> Result<(), BoxError> {
        let path = format!("/v2/gn/split/cobv/{txid}/vinculo");
        self.execute(Method::DELETE, &path, &[], None::<&()>).await?;
        Ok(())
    }
}
