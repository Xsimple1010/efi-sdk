//! Testes do módulo de split.
//!
//! - Testes unitários: serialização/desserialização usando os JSONs da
//!   documentação da Efí e validações locais (rodam offline).
//! - Testes de homologação (`mod homologacao`): chamam a API real da Efí, por isso
//!   são `#[ignore]`. Variáveis de ambiente:
//!
//!   | variável            | uso                                                        |
//!   |---------------------|------------------------------------------------------------|
//!   | `EFI_CLIENT_ID`     | credencial de homologação                                  |
//!   | `EFI_CLIENT_SECRET` | credencial de homologação                                  |
//!   | `EFI_CERT_PEM`      | caminho do certificado em PEM (cert + chave)               |
//!   | `EFI_CHAVE_PIX`     | chave Pix da conta integradora (para criar cob/cobv)       |
//!   | `EFI_SPLIT_CPF`     | CPF do favorecido (conta Efí diferente da integradora)     |
//!   | `EFI_SPLIT_CONTA`   | número da conta Efí do favorecido                          |
//!   | `EFI_E2EID`         | (opcional) e2eid de um Pix recebido com split, p/ devolução|
//!
//!   As variáveis são lidas do arquivo `.env` na raiz do projeto (via `dotenvy`);
//!   as já definidas no shell têm prioridade. Veja `.env.example`.
//!
//!   ```text
//!   cargo test split::tests::homologacao -- --ignored --nocapture --test-threads=1
//!   ```
//!
//!   Dev-dependencies necessárias:
//!
//!   ```toml
//!   [dev-dependencies]
//!   dotenvy = "0.15"
//!   tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
//!   ```

use serde_json::json;

use super::models::*;

fn config_exemplo() -> SplitConfigRequest {
    SplitConfigRequest {
        descricao: "Batatinha frita 1, 2, 3".into(),
        lancamento: Lancamento { imediato: true },
        split: SplitDefinicao {
            divisao_tarifa: DivisaoTarifa::AssumirTotal,
            minha_parte: MinhaParte {
                tipo: TipoRepasse::Porcentagem,
                valor: "60.00".into(),
            },
            repasses: vec![
                Repasse {
                    tipo: TipoRepasse::Porcentagem,
                    valor: "15.00".into(),
                    favorecido: Favorecido::pessoa_fisica("12345678909", "1234567"),
                },
                Repasse {
                    tipo: TipoRepasse::Porcentagem,
                    valor: "25.00".into(),
                    favorecido: Favorecido::pessoa_fisica("94271564656", "7654321"),
                },
            ],
        },
    }
}

fn repasse_fixo(n: usize) -> Repasse {
    Repasse {
        tipo: TipoRepasse::Fixo,
        valor: "1.00".into(),
        favorecido: Favorecido::pessoa_juridica("32916731000178", format!("{n}")),
    }
}

// ─── Validação ───────────────────────────────────────────────────────────────

#[test]
fn validate_aceita_config_valida() {
    assert!(config_exemplo().validate().is_ok());
}

#[test]
fn validate_rejeita_sem_repasses() {
    let mut cfg = config_exemplo();
    cfg.split.repasses.clear();
    assert!(cfg.validate().is_err());
}

#[test]
fn validate_aceita_exatamente_20_repasses() {
    let mut cfg = config_exemplo();
    cfg.split.repasses = (0..MAX_REPASSES).map(repasse_fixo).collect();
    assert!(cfg.validate().is_ok());
}

#[test]
fn validate_rejeita_mais_de_20_repasses() {
    let mut cfg = config_exemplo();
    cfg.split.repasses = (0..=MAX_REPASSES).map(repasse_fixo).collect();
    let err = cfg.validate().unwrap_err();
    assert!(err.contains("20"), "mensagem inesperada: {err}");
}

// ─── Serialização ────────────────────────────────────────────────────────────

#[test]
fn serializa_config_como_na_documentacao() {
    let got = serde_json::to_value(config_exemplo()).unwrap();
    let want = json!({
        "descricao": "Batatinha frita 1, 2, 3",
        "lancamento": { "imediato": true },
        "split": {
            "divisaoTarifa": "assumir_total",
            "minhaParte": { "tipo": "porcentagem", "valor": "60.00" },
            "repasses": [
                {
                    "tipo": "porcentagem",
                    "valor": "15.00",
                    "favorecido": { "cpf": "12345678909", "conta": "1234567" }
                },
                {
                    "tipo": "porcentagem",
                    "valor": "25.00",
                    "favorecido": { "cpf": "94271564656", "conta": "7654321" }
                }
            ]
        }
    });
    assert_eq!(got, want);
}

#[test]
fn serializa_tipo_fixo_e_cnpj_sem_cpf() {
    let rep = repasse_fixo(7);
    let got = serde_json::to_value(&rep).unwrap();
    assert_eq!(
        got,
        json!({
            "tipo": "fixo",
            "valor": "1.00",
            "favorecido": { "cnpj": "32916731000178", "conta": "7" }
        })
    );
}

#[test]
fn divisao_tarifa_usa_snake_case() {
    for (v, s) in [
        (DivisaoTarifa::AssumirTotal, "assumir_total"),
        (DivisaoTarifa::Proporcional, "proporcional"),
        (DivisaoTarifa::DividirParteIgual, "dividir_parte_igual"),
    ] {
        assert_eq!(serde_json::to_value(v).unwrap(), json!(s));
    }
}

#[test]
fn serializa_devolucao() {
    let body = DevolucaoSplitRequest {
        valor: "0.01".into(),
    };
    assert_eq!(
        serde_json::to_value(body).unwrap(),
        json!({ "valor": "0.01" })
    );
}

// ─── Desserialização ─────────────────────────────────────────────────────────

#[test]
fn desserializa_config_criada() {
    let raw = json!({
        "id": "00000000000000000abcd",
        "status": "ATIVA",
        "txid": "SplitEstatico001",
        "descricao": "Batatinha frita 1, 2, 3",
        "lancamento": { "imediato": true },
        "split": {
            "divisaoTarifa": "assumir_total",
            "minhaParte": { "tipo": "porcentagem", "valor": "60.00" },
            "repasses": [{
                "tipo": "porcentagem",
                "valor": "15.00",
                "favorecido": { "conta": "1234567", "cpf": "12345678909" }
            }]
        }
    });
    let cfg: SplitConfig = serde_json::from_value(raw).unwrap();
    assert_eq!(cfg.id, "00000000000000000abcd");
    assert_eq!(cfg.status, "ATIVA");
    assert_eq!(cfg.txid.as_deref(), Some("SplitEstatico001"));
    assert_eq!(cfg.revisao, None);
    assert_eq!(cfg.split.divisao_tarifa, DivisaoTarifa::AssumirTotal);
    assert_eq!(cfg.split.repasses.len(), 1);
    assert_eq!(
        cfg.split.repasses[0].favorecido.cpf.as_deref(),
        Some("12345678909")
    );
}

#[test]
fn desserializa_config_consultada_com_revisao() {
    let raw = json!({
        "id": "abc",
        "status": "ATIVA",
        "revisao": 2,
        "descricao": "d",
        "lancamento": { "imediato": false },
        "split": {
            "divisaoTarifa": "assumir_total",
            "minhaParte": { "tipo": "fixo", "valor": "5.00" },
            "repasses": []
        }
    });
    let cfg: SplitConfig = serde_json::from_value(raw).unwrap();
    assert_eq!(cfg.revisao, Some(2));
    assert!(!cfg.lancamento.imediato);
    assert_eq!(cfg.split.minha_parte.tipo, TipoRepasse::Fixo);
}

fn cobranca_json(repasses: serde_json::Value, devolucoes: serde_json::Value) -> serde_json::Value {
    json!({
        "calendario": { "criacao": "2026-04-24T12:49:00.000Z", "expiracao": "864000" },
        "txid": "7978c0c97ea847e78e8849634473c1f1",
        "revisao": 0,
        "status": "CONCLUIDA",
        "valor": { "original": "3.50" },
        "chave": "e8471824-640e-40d0-b300-39356a3b28c7",
        "location": "qrcodespix.testesejaefi.com.br/v2/abc",
        "pixCopiaECola": "00020101021226830014BR.GOV.BCB.PIX",
        "pix": {
            "endToEndId": "E090893562026042412492e0c4b9b253",
            "txid": "14a51086bad14ae2899e3b484f12bbe6",
            "valor": "3.50",
            "chave": "e8471824-640e-40d0-b300-39356a3b28c7",
            "horario": "2026-04-24T12:49:49.000Z",
            "devolucoes": devolucoes
        },
        "config": {
            "id": "4d6aac6a548d4f7c9661a007064f03df",
            "status": "ATIVA",
            "revisao": 0,
            "descricao": "Config teste",
            "tipo": "COBRANCA_DINAMICA"
        },
        "split": {
            "minhaParte": {
                "conta": "292929",
                "protocolo": 3444717411u64,
                "valor": 263,
                "protocoloTarifa": 3444717412u64,
                "valorTarifa": 10,
                "dataEfetivacao": "2026-04-24T12:49:51.000Z"
            },
            "repasses": repasses
        }
    })
}

fn parte(conta: &str, valor: i64) -> serde_json::Value {
    json!({
        "conta": conta,
        "protocolo": 1u64,
        "valor": valor,
        "protocoloTarifa": 2u64,
        "valorTarifa": 0,
        "dataEfetivacao": "2026-04-24T12:49:51.000Z"
    })
}

fn devolucao(id: &str, status: &str) -> serde_json::Value {
    json!({
        "id": id,
        "rtrId": format!("D0908935620260424{id}"),
        "valor": "0.30",
        "horario": { "solicitacao": "2026-04-24T12:53:33.000Z" },
        "status": status
    })
}

#[test]
fn cobranca_aceita_repasses_e_devolucoes_como_objeto_unico() {
    let raw = cobranca_json(parte("292930", 87), devolucao("1", "DEVOLVIDO"));
    let cob: CobrancaSplit = serde_json::from_value(raw).unwrap();

    assert_eq!(cob.status, "CONCLUIDA");
    assert_eq!(cob.valor.original, "3.50");
    assert_eq!(
        cob.config.as_ref().unwrap().id,
        "4d6aac6a548d4f7c9661a007064f03df"
    );

    let split = cob.split.unwrap();
    assert_eq!(split.minha_parte.as_ref().unwrap().valor, 263);
    assert_eq!(split.minha_parte.unwrap().valor_tarifa, Some(10));
    let repasses = split.repasses.unwrap().into_vec();
    assert_eq!(repasses.len(), 1);
    assert_eq!(repasses[0].valor, 87);

    let devs = cob.pix.unwrap().devolucoes.unwrap().into_vec();
    assert_eq!(devs.len(), 1);
    assert_eq!(devs[0].status, "DEVOLVIDO");
}

#[test]
fn cobranca_aceita_repasses_e_devolucoes_como_lista() {
    let raw = cobranca_json(
        json!([parte("292930", 50), parte("292931", 37)]),
        json!([devolucao("1", "NAO_REALIZADO"), devolucao("2", "DEVOLVIDO")]),
    );
    let cob: CobrancaSplit = serde_json::from_value(raw).unwrap();

    let repasses = cob.split.unwrap().repasses.unwrap().into_vec();
    assert_eq!(repasses.iter().map(|r| r.valor).sum::<i64>(), 87);

    let devs = cob.pix.unwrap().devolucoes.unwrap().into_vec();
    assert_eq!(devs.len(), 2);
    assert_eq!(devs[0].status, "NAO_REALIZADO");
    assert_eq!(devs[1].id, "2");
}

#[test]
fn cobranca_sem_pix_nem_split_ainda_desserializa() {
    // Cobrança ativa, ainda não paga.
    let raw = json!({
        "calendario": { "criacao": "2026-04-24T12:49:00.000Z", "expiracao": "3600" },
        "txid": "abc",
        "status": "ATIVA",
        "valor": { "original": "1.00" },
        "chave": "chave"
    });
    let cob: CobrancaSplit = serde_json::from_value(raw).unwrap();
    assert!(cob.pix.is_none());
    assert!(cob.split.is_none());
    assert!(cob.config.is_none());
}

#[test]
fn cobv_desserializa_campos_extras() {
    let raw = json!({
        "calendario": {
            "criacao": "2026-04-24T16:42:30.000Z",
            "dataDeVencimento": "2026-12-01",
            "validadeAposVencimento": 30
        },
        "txid": "aaazazdasddwdefdmf1777048949890",
        "revisao": 0,
        "status": "ATIVA",
        "devedor": { "nome": "Francisco da Silva", "cpf": "12345678909" },
        "recebedor": { "nome": "INTELLECTI SOLUTIONS LTDA", "cnpj": "32916731000178" },
        "valor": { "original": "4.45" },
        "chave": "5f84a4c5-c5cb-4599-9f13-7eb4d419dacc",
        "loc": { "id": 49, "location": "qrcodespix/v2/cobv/x", "tipoCob": "cobv" }
    });
    let cob: CobrancaSplit = serde_json::from_value(raw).unwrap();
    assert_eq!(cob.devedor.unwrap()["cpf"], "12345678909");
    assert_eq!(cob.recebedor.unwrap()["cnpj"], "32916731000178");
    assert_eq!(cob.calendario["validadeAposVencimento"], 30);
}

#[test]
fn desserializa_resposta_de_devolucao() {
    let raw = json!({
        "id": "identificadorUnico001",
        "rtrId": "D09089356202604092025abcdefg1234",
        "valor": "0.01",
        "horario": { "solicitacao": "2026-04-09T20:25:25.955Z" },
        "status": "EM_PROCESSAMENTO"
    });
    let dev: DevolucaoSplit = serde_json::from_value(raw).unwrap();
    assert_eq!(dev.id, "identificadorUnico001");
    assert_eq!(dev.status, "EM_PROCESSAMENTO");
    assert_eq!(dev.valor, "0.01");
}

// ─── Homologação (rede + credenciais; rode com --ignored) ────────────────────

mod homologacao {
    use reqwest::Method;

    use super::*;
    use crate::Efi;

    /// Lê a variável do ambiente, carregando antes o `.env` (uma única vez).
    /// Variáveis já definidas no shell têm prioridade sobre o `.env`.
    fn env(key: &str) -> String {
        static CARREGAR_DOTENV: std::sync::Once = std::sync::Once::new();
        CARREGAR_DOTENV.call_once(|| {
            dotenv::dotenv().ok();
        });

        std::env::var(key)
            .unwrap_or_else(|_| panic!("variável {key} não definida (shell ou arquivo .env)"))
    }

    fn efi() -> Efi {
        Efi::new(
            env("EFI_CLIENT_ID"),
            env("EFI_CLIENT_SECRET"),
            env("EFI_CERT_PEM"),
            false, // homologação
        )
        .expect("falha ao criar o cliente Efí")
    }

    /// Identificador único. txid da Efí: 26 a 35 caracteres [a-zA-Z0-9].
    fn unico(prefixo: &str) -> String {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        format!("{prefixo}{nanos:0>20x}")
    }

    fn config_homologacao() -> SplitConfigRequest {
        let mut cfg = config_exemplo();
        // O favorecido precisa ser uma conta Efí válida e diferente da integradora
        // (em homologação, crie uma subconta). Um único repasse de 40%.
        cfg.split.repasses = vec![Repasse {
            tipo: TipoRepasse::Porcentagem,
            valor: "40.00".into(),
            favorecido: Favorecido::pessoa_fisica(env("EFI_SPLIT_CPF"), env("EFI_SPLIT_CONTA")),
        }];
        cfg
    }

    /// `PUT /v2/cob/:txid` — a criação da cobrança ainda não faz parte do SDK,
    /// então o teste usa o helper interno `execute`.
    async fn criar_cob(efi: &Efi, txid: &str) -> serde_json::Value {
        let body = json!({
            "calendario": { "expiracao": 3600 },
            "valor": { "original": "1.00" },
            "chave": env("EFI_CHAVE_PIX"),
            "solicitacaoPagador": "Teste SDK split"
        });
        efi.split
            .execute(Method::PUT, &format!("/v2/cob/{txid}"), &[], Some(&body))
            .await
            .expect("falha ao criar cob")
            .json()
            .await
            .unwrap()
    }

    /// `PUT /v2/cobv/:txid`.
    async fn criar_cobv(efi: &Efi, txid: &str) -> serde_json::Value {
        let body = json!({
            "calendario": { "dataDeVencimento": "2030-12-31", "validadeAposVencimento": 30 },
            "devedor": {
                "cpf": "12345678909",
                "nome": "Francisco da Silva",
                "logradouro": "Alameda Souza, Numero 80, Bairro Braz",
                "cidade": "Recife",
                "uf": "PE",
                "cep": "70011750"
            },
            "valor": { "original": "1.00" },
            "chave": env("EFI_CHAVE_PIX"),
            "solicitacaoPagador": "Teste SDK split cobv"
        });
        efi.split
            .execute(Method::PUT, &format!("/v2/cobv/{txid}"), &[], Some(&body))
            .await
            .expect("falha ao criar cobv")
            .json()
            .await
            .unwrap()
    }

    // ── Config ───────────────────────────────────────────────────────────────

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn config_criar_sem_id() {
        let cfg = efi()
            .split
            .criar_config(&config_homologacao())
            .await
            .unwrap();
        assert_eq!(cfg.status, "ATIVA");
        assert!(!cfg.id.is_empty());
        assert_eq!(cfg.split.repasses.len(), 1);
        assert_eq!(cfg.split.minha_parte.valor, "60.00");
    }

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn config_criar_com_id_e_atualizar() {
        let id = unico("sdkcfg");
        let efi = efi();

        let criada = efi
            .split
            .criar_ou_atualizar_config(&id, &config_homologacao())
            .await
            .unwrap();
        assert_eq!(criada.status, "ATIVA");

        // Mesmo id de novo = atualização (nova revisão), não erro.
        let mut nova = config_homologacao();
        nova.descricao = "Atualizada pelo teste".into();
        let atualizada = efi
            .split
            .criar_ou_atualizar_config(&id, &nova)
            .await
            .unwrap();
        assert_eq!(atualizada.status, "ATIVA");
        assert_eq!(atualizada.descricao, "Atualizada pelo teste");
    }

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn config_consultar() {
        let efi = efi();
        let cfg = efi.split.criar_config(&config_homologacao()).await.unwrap();

        let ultima = efi.split.consultar_config(&cfg.id, None).await.unwrap();
        assert_eq!(ultima.id, cfg.id);

        let rev0 = efi.split.consultar_config(&cfg.id, Some(0)).await.unwrap();
        assert_eq!(rev0.revisao, Some(0));
    }

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn config_com_mais_de_20_repasses_falha_antes_da_rede() {
        let mut cfg = config_homologacao();
        cfg.split.repasses = (0..=MAX_REPASSES).map(repasse_fixo).collect();
        let err = efi()
            .split
            .criar_config(&cfg)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("20"), "mensagem inesperada: {err}");
    }

    // ── Cobrança imediata (cob) ──────────────────────────────────────────────

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn cob_fluxo_vincular_consultar_desvincular() {
        let efi = efi();
        let txid = unico("sdkcob");
        let config_id = unico("sdkcfg");

        let config = efi
            .split
            .criar_ou_atualizar_config(&config_id, &config_homologacao())
            .await
            .unwrap();

        let cob = criar_cob(&efi, &txid).await;
        assert_eq!(cob["txid"], txid.as_str());
        assert_eq!(cob["status"], "ATIVA");

        // Diagnóstico: status real da cob logo antes do vínculo (só imprime).
        if let Ok(resp) = efi
            .split
            .execute(Method::GET, &format!("/v2/cob/{txid}"), &[], None::<&()>)
            .await
        {
            let atual: serde_json::Value = resp.json().await.unwrap_or_default();
            println!("status da cob antes de vincular: {}", atual["status"]);
        }

        // vincula
        efi.split.vincular_cob(&txid, &config.id).await.unwrap();

        // consulta: deve apontar para a config
        let consultada = efi.split.consultar_cob(&txid).await.unwrap();
        assert_eq!(consultada.txid, txid);
        assert_eq!(consultada.valor.original, "1.00");
        assert_eq!(
            consultada.config.as_ref().map(|c| c.id.as_str()),
            Some(config.id.as_str())
        );
        // ainda não foi paga
        assert!(consultada.pix.is_none());

        // desvincula
        efi.split.desvincular_cob(&txid).await.unwrap();
    }

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn cob_vincular_a_config_inexistente_falha() {
        let efi = efi();
        let txid = unico("sdkcob");
        criar_cob(&efi, &txid).await;

        let err = efi
            .split
            .vincular_cob(&txid, "configquenaoexiste000000")
            .await
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("Erro 4"), "mensagem inesperada: {err}");
    }

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn cob_consultar_txid_inexistente_traz_corpo_do_erro() {
        let err = efi()
            .split
            .consultar_cob("txidquenaoexiste0000000000000000")
            .await
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("Erro 4"), "mensagem inesperada: {err}");
        assert!(err.len() > "Erro 404 Not Found: ".len(), "sem corpo: {err}");
    }

    // ── Cobrança com vencimento (cobv) ───────────────────────────────────────

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn cobv_fluxo_vincular_consultar_desvincular() {
        let efi = efi();
        let txid = unico("sdkcobv");
        let config_id = unico("sdkcfg");

        let config = efi
            .split
            .criar_ou_atualizar_config(&config_id, &config_homologacao())
            .await
            .unwrap();

        let cobv = criar_cobv(&efi, &txid).await;
        assert_eq!(cobv["txid"], txid.as_str());

        efi.split.vincular_cobv(&txid, &config.id).await.unwrap();

        let consultada = efi.split.consultar_cobv(&txid).await.unwrap();
        assert_eq!(consultada.txid, txid);
        assert_eq!(
            consultada.config.as_ref().map(|c| c.id.as_str()),
            Some(config.id.as_str())
        );
        assert_eq!(consultada.calendario["dataDeVencimento"], "2030-12-31");

        efi.split.desvincular_cobv(&txid).await.unwrap();
    }

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn cobv_consultar_txid_inexistente_falha() {
        let err = efi()
            .split
            .consultar_cobv("txidquenaoexiste0000000000000000")
            .await
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("Erro 4"), "mensagem inesperada: {err}");
    }

    // ── Devolução ────────────────────────────────────────────────────────────

    /// Precisa de um Pix já recebido numa cobrança com split. Pague uma cobrança
    /// vinculada (ex.: gerada pelo teste de cob, com o app Efí de homologação) e
    /// informe o e2eid em `EFI_E2EID`.
    #[tokio::test]
    #[ignore = "precisa de um Pix recebido com split (EFI_E2EID)"]
    async fn devolucao_parcial_de_pix_com_split() {
        let e2eid = env("EFI_E2EID");
        let id = unico("sdkdev");

        let dev = efi()
            .split
            .solicitar_devolucao(&e2eid, &id, "0.01")
            .await
            .unwrap();

        assert_eq!(dev.id, id);
        assert_eq!(dev.valor, "0.01");
        assert!(
            ["EM_PROCESSAMENTO", "DEVOLVIDO"].contains(&dev.status.as_str()),
            "status inesperado: {}",
            dev.status
        );
    }

    #[tokio::test]
    #[ignore = "chama a API de homologação da Efí (precisa de credenciais)"]
    async fn devolucao_de_e2eid_inexistente_falha() {
        let err = efi()
            .split
            .solicitar_devolucao(
                "E00000000000000000000000000000000",
                &unico("sdkdev"),
                "0.01",
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("Erro 4"), "mensagem inesperada: {err}");
    }
}
