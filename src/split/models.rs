use serde::{Deserialize, Serialize};

use crate::pix::webhook::Devolucao;

// ─── Configuração do split ───────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoRepasse {
    Porcentagem,
    Fixo,
}

/// Como a tarifa da Efí é dividida entre as partes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DivisaoTarifa {
    AssumirTotal,
    Proporcional,
    DividirParteIgual,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lancamento {
    pub imediato: bool,
}

/// Parte que fica com a conta integradora.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MinhaParte {
    pub tipo: TipoRepasse,
    /// Ex.: `"60.00"` (porcentagem) ou `"10.50"` (fixo).
    pub valor: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Favorecido {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpf: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cnpj: Option<String>,
    /// Número da conta Efí do favorecido, sem o dígito verificador
    /// (nos testes, `774355` funcionou para a conta `774355-6`).
    pub conta: String,
}

impl Favorecido {
    pub fn pessoa_fisica(cpf: impl Into<String>, conta: impl Into<String>) -> Self {
        Self {
            cpf: Some(cpf.into()),
            cnpj: None,
            conta: conta.into(),
        }
    }

    pub fn pessoa_juridica(cnpj: impl Into<String>, conta: impl Into<String>) -> Self {
        Self {
            cpf: None,
            cnpj: Some(cnpj.into()),
            conta: conta.into(),
        }
    }

    /// Monta o favorecido a partir de dados "soltos" (ex.: vindos do banco).
    ///
    /// - `documento`: CPF (11 dígitos) ou CNPJ (14); pontuação é ignorada.
    /// - `conta`: número da conta Efí; pontuação e o dígito após o hífen são
    ///   ignorados (`"774355-6"` vira `"774355"`).
    ///
    /// Não valida dígitos verificadores, só o tamanho.
    pub fn from_documento(documento: &str, conta: &str) -> Result<Self, String> {
        let doc: String = documento.chars().filter(|c| c.is_ascii_digit()).collect();
        let conta: String = conta
            .split('-')
            .next()
            .unwrap_or_default()
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect();

        if conta.is_empty() {
            return Err("conta Efí vazia ou inválida".into());
        }

        match doc.len() {
            11 => Ok(Self::pessoa_fisica(doc, conta)),
            14 => Ok(Self::pessoa_juridica(doc, conta)),
            n => Err(format!(
                "documento deve ter 11 (CPF) ou 14 (CNPJ) dígitos, recebido: {n}"
            )),
        }
    }
}

#[cfg(test)]
mod favorecido_tests {
    use super::*;

    #[test]
    fn cpf_com_pontuacao_e_conta_com_digito() {
        let f = Favorecido::from_documento("123.456.789-09", "774355-6").unwrap();
        assert_eq!(f.cpf.as_deref(), Some("12345678909"));
        assert_eq!(f.cnpj, None);
        assert_eq!(f.conta, "774355");
    }

    #[test]
    fn cnpj_e_detectado_pelo_tamanho() {
        let f = Favorecido::from_documento("32.916.731/0001-78", "1234567").unwrap();
        assert_eq!(f.cnpj.as_deref(), Some("32916731000178"));
        assert_eq!(f.cpf, None);
        assert_eq!(f.conta, "1234567");
    }

    #[test]
    fn rejeita_documento_com_tamanho_invalido() {
        assert!(Favorecido::from_documento("123", "1").is_err());
        assert!(Favorecido::from_documento("", "1").is_err());
    }

    #[test]
    fn rejeita_conta_vazia() {
        assert!(Favorecido::from_documento("12345678909", "").is_err());
        assert!(Favorecido::from_documento("12345678909", "-6").is_err());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repasse {
    pub tipo: TipoRepasse,
    pub valor: String,
    pub favorecido: Favorecido,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitDefinicao {
    #[serde(rename = "divisaoTarifa")]
    pub divisao_tarifa: DivisaoTarifa,
    #[serde(rename = "minhaParte")]
    pub minha_parte: MinhaParte,
    pub repasses: Vec<Repasse>,
}

/// Corpo de `POST /v2/gn/split/config` e `PUT /v2/gn/split/config/:id`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitConfigRequest {
    pub descricao: String,
    pub lancamento: Lancamento,
    pub split: SplitDefinicao,
}

/// Limite de contas de repasse por configuração (documentação Efí).
pub const MAX_REPASSES: usize = 20;

impl SplitConfigRequest {
    /// Validações locais simples, antes de ir para a API.
    pub fn validate(&self) -> Result<(), String> {
        let n = self.split.repasses.len();
        if n == 0 {
            return Err("o split precisa de ao menos um repasse".into());
        }
        if n > MAX_REPASSES {
            return Err(format!(
                "o split aceita no máximo {MAX_REPASSES} repasses (recebido: {n})"
            ));
        }
        Ok(())
    }
}

/// Resposta de criação/consulta de configuração.
#[derive(Debug, Clone, Deserialize)]
pub struct SplitConfig {
    pub id: String,
    pub status: String,
    pub txid: Option<String>,
    pub revisao: Option<u32>,
    pub descricao: String,
    pub lancamento: Lancamento,
    pub split: SplitDefinicao,
}

// ─── Cobrança (cob / cobv) com split ─────────────────────────────────────────

/// A documentação mostra alguns campos ora como objeto, ora como lista;
/// aceita os dois formatos.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum OneOrMany<T> {
    One(T),
    Many(Vec<T>),
}

impl<T> OneOrMany<T> {
    pub fn into_vec(self) -> Vec<T> {
        match self {
            Self::One(v) => vec![v],
            Self::Many(v) => v,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ValorCobranca {
    pub original: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PixSplit {
    #[serde(rename = "endToEndId")]
    pub end_to_end_id: String,
    pub txid: Option<String>,
    pub valor: String,
    pub chave: Option<String>,
    pub horario: Option<String>,
    pub devolucoes: Option<OneOrMany<Devolucao>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfigResumo {
    pub id: String,
    pub status: String,
    pub revisao: Option<u32>,
    pub descricao: Option<String>,
    pub tipo: Option<String>,
}

/// Valores em centavos.
#[derive(Debug, Clone, Deserialize)]
pub struct ParteEfetivada {
    pub conta: String,
    pub protocolo: Option<u64>,
    pub valor: i64,
    #[serde(rename = "protocoloTarifa")]
    pub protocolo_tarifa: Option<u64>,
    #[serde(rename = "valorTarifa")]
    pub valor_tarifa: Option<i64>,
    #[serde(rename = "dataEfetivacao")]
    pub data_efetivacao: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SplitResultado {
    #[serde(rename = "minhaParte")]
    pub minha_parte: Option<ParteEfetivada>,
    pub repasses: Option<OneOrMany<ParteEfetivada>>,
}

/// Resposta de `GET /v2/gn/split/cob/:txid` e `GET /v2/gn/split/cobv/:txid`.
///
/// Campos que diferem entre cob e cobv (calendário, devedor, recebedor, loc)
/// ficam como `serde_json::Value`.
#[derive(Debug, Clone, Deserialize)]
pub struct CobrancaSplit {
    pub calendario: serde_json::Value,
    pub txid: String,
    pub revisao: Option<u32>,
    pub status: String,
    pub devedor: Option<serde_json::Value>,
    pub recebedor: Option<serde_json::Value>,
    pub valor: ValorCobranca,
    pub chave: String,
    pub loc: Option<serde_json::Value>,
    pub location: Option<String>,
    #[serde(rename = "pixCopiaECola")]
    pub pix_copia_e_cola: Option<String>,
    pub pix: Option<PixSplit>,
    pub config: Option<ConfigResumo>,
    pub split: Option<SplitResultado>,
}

// ─── Devolução ───────────────────────────────────────────────────────────────

/// Corpo de `PUT /v2/gn/split/pix/:e2eid/devolucao/:id`.
#[derive(Debug, Clone, Serialize)]
pub struct DevolucaoSplitRequest {
    /// Ex.: `"0.01"`.
    pub valor: String,
}

/// Resposta da devolução (status inicial: `EM_PROCESSAMENTO`).
pub type DevolucaoSplit = Devolucao;
