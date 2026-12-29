# sat-descarga-masiva

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![crates.io downloads](https://img.shields.io/crates/d/sat-descarga-masiva?style=social&logo=rust)](https://crates.io/crates/sat-descarga-masiva)
[![docs.rs](https://img.shields.io/docsrs/sat-descarga-masiva?style=social&logo=docsdotrs)](https://docs.rs/sat-descarga-masiva)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/sat-descarga-masiva/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/sat-descarga-masiva/actions/workflows/ci.yml)

Cliente para a versão 1.5 do web service do SAT, a autoridade fiscal do México,
para baixar em massa notas fiscais (CFDI) e comprovantes de retenção.

A API e sua documentação estão em espanhol, assim como o próprio serviço.

## Uso

```sh
cargo add sat-descarga-masiva --features cliente
```

```rust,no_run
use sat_descarga_masiva::{Cliente, Consulta, Fiel, Servicio};
use std::fs;

async fn download() -> Result<(), Box<dyn std::error::Error>> {
    let fiel = Fiel::new(&fs::read("efirma.cer")?, &fs::read("efirma.key")?, "password")?;
    let mut client = Cliente::new(Servicio::cfdi(), fiel)?;

    let (start, end) = ("2026-01-01T00:00:00".parse()?, "2026-01-31T23:59:59".parse()?);
    let id = client.solicitar(&Consulta::recibidos(start, end)).await?;

    // Minutes or hours later:
    let progress = client.verificar(&id).await?;
    for package in progress.paquetes() {
        fs::write(format!("{package}.zip"), client.descargar(package).await?)?;
    }
    Ok(())
}
```

O exemplo [`descargar`](../examples/descargar.rs) percorre todo o processo,
incluindo a espera.

## O que ele oferece

- **As quatro etapas do serviço**: autenticação, solicitação, verificação e
  download, para notas fiscais e para comprovantes de retenção.
- **Todos os critérios da versão 1.5**: emitidos, recebidos ou por folio fiscal;
  XML ou metadados; status, tipo, complemento e contrapartes.
- **As regras do SAT verificadas antes do envio**, para que nenhuma solicitação
  seja desperdiçada.
- **Assinaturas com a e.firma em Rust puro**, sem OpenSSL. Ele lê os arquivos
  `.cer` e `.key` diretamente e distingue a e.firma do selo digital.
- **Qualquer cliente HTTP.** Sem a feature `cliente`, o crate apenas monta as
  requisições e lê as respostas, e você as envia.

## Antes de usar

- **Uma solicitação leva** de minutos a horas, e às vezes dias. Verifique-a a
  cada vários minutos.
- **Guarde o identificador de cada solicitação.** O SAT rejeita uma solicitação
  idêntica a outra em andamento e permite apenas duas solicitações de XML com os
  mesmos critérios.
- **Salve os pacotes assim que os obtiver.** Eles expiram após 72 horas, e cada
  um pode ser baixado duas vezes.
- **Cuide bem da e.firma.** Ela equivale à sua assinatura de próprio punho. Não
  faça commit dela em um repositório nem a compartilhe.

## Como é testado

O SAT não tem ambiente de testes, então os testes automatizados usam uma e.firma
fictícia e um servidor local que imita as respostas dele. As assinaturas são
verificadas com a chave pública, e a forma canônica delas foi conferida com o
`xmllint`. As mensagens têm a mesma estrutura das do
[phpcfdi/sat-ws-descarga-masiva](https://github.com/phpcfdi/sat-ws-descarga-masiva),
a referência da comunidade.

A versão 1.0.0 não foi testada contra o serviço em produção. Se algo falhar lá,
abra uma issue, sem a sua e.firma nem a mensagem que foi enviada.

## Features

| Feature | O que adiciona |
|---|---|
| `cliente` | `Cliente`, que envia as requisições com [`reqwest`](https://crates.io/crates/reqwest) |

## Versão mínima de Rust suportada

Rust 1.88.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/sat-descarga-masiva/discussions)
para perguntas.

## Licença

O [sat-descarga-masiva](https://github.com/fernandodilland/sat-descarga-masiva)
é distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).

Este projeto não é afiliado ao Servicio de Administración Tributaria.
