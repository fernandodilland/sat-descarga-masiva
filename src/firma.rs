//! Los mensajes SOAP y su firma XML.
//!
//! El servicio valida la firma sobre la forma canónica exclusiva del XML. Para no
//! depender de un canonizador, los mensajes se escriben ya en esa forma: sin
//! espacios, con los atributos en orden y sin etiquetas vacías abreviadas.
use crate::{Error, Fiel, consulta::Preparada, fecha::utc};
use base64::{Engine as _, prelude::BASE64_STANDARD};
use sha1::{Digest, Sha1};
use std::{
    fmt::Write as _,
    time::{Duration, SystemTime},
};

const WSS: &str = "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss";
const DSIG: &str = "http://www.w3.org/2000/09/xmldsig#";
const C14N: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
const DES: &str = "http://DescargaMasivaTerceros.sat.gob.mx";
const SOAP: &str = "http://schemas.xmlsoap.org/soap/envelope/";

/// Escapa un texto como lo hace la forma canónica.
fn texto(valor: &str) -> String {
    escapar(valor).replace('>', "&gt;")
}

/// Escapa un atributo como lo hace la forma canónica, que en ellos no cambia `>`.
fn atributo(valor: &str) -> String {
    let valor = escapar(valor).replace('"', "&quot;");
    valor.replace('\t', "&#x9;").replace('\n', "&#xA;")
}

fn escapar(valor: &str) -> String {
    valor
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('\r', "&#xD;")
}

/// Firma un fragmento en forma canónica y devuelve el elemento `Signature`.
fn firma(fiel: &Fiel, fragmento: &str, uri: &str, key_info: &str) -> Result<String, Error> {
    let resumen = BASE64_STANDARD.encode(Sha1::digest(fragmento));
    let contenido = format!(
        "<CanonicalizationMethod Algorithm=\"{C14N}\"></CanonicalizationMethod>\
         <SignatureMethod Algorithm=\"{DSIG}rsa-sha1\"></SignatureMethod>\
         <Reference URI=\"{uri}\">\
         <Transforms><Transform Algorithm=\"{C14N}\"></Transform></Transforms>\
         <DigestMethod Algorithm=\"{DSIG}sha1\"></DigestMethod>\
         <DigestValue>{resumen}</DigestValue>\
         </Reference>"
    );
    let valor = fiel.firmar(&format!(
        "<SignedInfo xmlns=\"{DSIG}\">{contenido}</SignedInfo>"
    ))?;
    Ok(format!(
        "<Signature xmlns=\"{DSIG}\"><SignedInfo>{contenido}</SignedInfo>\
         <SignatureValue>{valor}</SignatureValue>{key_info}</Signature>"
    ))
}

/// El mensaje que abre una sesión, válido durante cinco minutos.
pub(crate) fn autenticacion(fiel: &Fiel, ahora: SystemTime) -> Result<String, Error> {
    let (creado, vence) = (utc(ahora), utc(ahora + Duration::from_secs(300)));
    let certificado = fiel.certificado();
    let vigencia = format!("<u:Created>{creado}</u:Created><u:Expires>{vence}</u:Expires>");
    let wsu = format!("{WSS}-wssecurity-utility-1.0.xsd");
    let x509 = format!("{WSS}-x509-token-profile-1.0#X509v3");

    // Solo tiene que ser único dentro del mensaje.
    let mut id = String::from("uuid-");
    for (i, byte) in Sha1::digest(format!("{creado}{certificado}"))
        .iter()
        .take(16)
        .enumerate()
    {
        let guion = if matches!(i, 4 | 6 | 8 | 10) { "-" } else { "" };
        let _ = write!(id, "{guion}{byte:02x}");
    }
    id.push_str("-1");

    let key_info = format!(
        "<KeyInfo><o:SecurityTokenReference>\
         <o:Reference URI=\"#{id}\" ValueType=\"{x509}\"/>\
         </o:SecurityTokenReference></KeyInfo>"
    );
    let fragmento = format!("<u:Timestamp xmlns:u=\"{wsu}\" u:Id=\"_0\">{vigencia}</u:Timestamp>");
    let firma = firma(fiel, &fragmento, "#_0", &key_info)?;
    Ok(format!(
        "<s:Envelope xmlns:s=\"{SOAP}\" xmlns:u=\"{wsu}\"><s:Header>\
         <o:Security xmlns:o=\"{WSS}-wssecurity-secext-1.0.xsd\" s:mustUnderstand=\"1\">\
         <u:Timestamp u:Id=\"_0\">{vigencia}</u:Timestamp>\
         <o:BinarySecurityToken u:Id=\"{id}\" ValueType=\"{x509}\" \
         EncodingType=\"{WSS}-soap-message-security-1.0#Base64Binary\">{certificado}\
         </o:BinarySecurityToken>{firma}</o:Security></s:Header>\
         <s:Body><Autentica xmlns=\"http://DescargaMasivaTerceros.gob.mx\"/></s:Body>\
         </s:Envelope>"
    ))
}

/// El mensaje que solicita documentos.
pub(crate) fn solicitud(fiel: &Fiel, consulta: &Preparada) -> Result<String, Error> {
    let mut receptores = String::new();
    if !consulta.receptores.is_empty() {
        receptores.push_str("<des:RfcReceptores>");
        for rfc in &consulta.receptores {
            let _ = write!(
                receptores,
                "<des:RfcReceptor>{}</des:RfcReceptor>",
                texto(rfc)
            );
        }
        receptores.push_str("</des:RfcReceptores>");
    }
    mensaje(
        fiel,
        consulta.operacion,
        "solicitud",
        &consulta.atributos,
        &receptores,
    )
}

/// Un mensaje con un solo elemento firmado. Los atributos van en orden
/// alfabético.
pub(crate) fn mensaje(
    fiel: &Fiel,
    operacion: &str,
    elemento: &str,
    atributos: &[(&str, String)],
    contenido: &str,
) -> Result<String, Error> {
    let mut etiqueta = format!("des:{elemento}");
    for (nombre, valor) in atributos {
        let _ = write!(etiqueta, " {nombre}=\"{}\"", atributo(valor));
    }
    let key_info = format!(
        "<KeyInfo><X509Data><X509IssuerSerial>\
         <X509IssuerName>{}</X509IssuerName><X509SerialNumber>{}</X509SerialNumber>\
         </X509IssuerSerial><X509Certificate>{}</X509Certificate></X509Data></KeyInfo>",
        texto(fiel.emisor()),
        fiel.numero_serie(),
        fiel.certificado(),
    );
    let fragmento = format!(
        "<des:{operacion} xmlns:des=\"{DES}\"><{etiqueta}>{contenido}</des:{elemento}>\
         </des:{operacion}>"
    );
    let firma = firma(fiel, &fragmento, "", &key_info)?;
    Ok(format!(
        "<s:Envelope xmlns:s=\"{SOAP}\" xmlns:des=\"{DES}\" xmlns:xd=\"{DSIG}\">\
         <s:Header/><s:Body><des:{operacion}><{etiqueta}>{contenido}{firma}</des:{elemento}>\
         </des:{operacion}></s:Body></s:Envelope>"
    ))
}
