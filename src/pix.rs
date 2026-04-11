use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct PixCob {
    pub calendario: Calendario,
    pub tx_id: String,
    pub revisao: i32,
    pub status: String,
    pub valor: Valor,
    pub chave: String,
    // pub devedor: Devedor,
    pub solicitacao_pagador: String,
    pub loc: Loc,
    pub location: String,
    pub pix_copia_cola: String,
    pub qr_code: String,
    pub img_qr_code: String,
    pub link_view: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Calendario {
    pub criacao: String,
    pub expiracao: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Valor {
    pub original: String,
}

// #[derive(Debug, Serialize, Deserialize)]
// pub struct Devedor {
//     pub cpf: String,
//     pub nome: String,
// }

#[derive(Debug, Serialize, Deserialize)]
pub struct Loc {
    pub id: i32,
    pub location: String,

    #[serde(rename = "tipoCob")]
    pub tipo_cob: String,
    pub criacao: String,
}
