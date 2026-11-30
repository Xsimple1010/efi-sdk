//! Devolução de Pix com split: `/v2/gn/split/pix/:e2eid/devolucao/:id`.

use reqwest::Method;

use super::{models::*, BoxError, EfiSplit};

impl EfiSplit {
    /// `PUT /v2/gn/split/pix/:e2eid/devolucao/:id` (201). Escopo: `gn.pix.write`.
    ///
    /// Atenção: a devolução debita apenas a conta integradora; as contas
    /// favorecidas não são debitadas nem notificadas.
    pub async fn solicitar_devolucao(
        &self,
        e2eid: &str,
        id: &str,
        valor: impl Into<String>,
    ) -> Result<DevolucaoSplit, BoxError> {
        let path = format!("/v2/gn/split/pix/{e2eid}/devolucao/{id}");
        let body = DevolucaoSplitRequest { valor: valor.into() };

        let resp = self.execute(Method::PUT, &path, &[], Some(&body)).await?;
        Ok(resp.json::<DevolucaoSplit>().await?)
    }
}
