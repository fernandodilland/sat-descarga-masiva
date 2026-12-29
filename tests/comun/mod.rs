//! Una e.firma ficticia y respuestas con la forma de las del SAT.
// Cada archivo de pruebas usa solo una parte.
#![allow(dead_code)]
use sat_descarga_masiva::Fiel;

pub const CONTRASENA: &str = "12345678a";
pub const CER: &[u8] = include_bytes!("../datos/ficticia.cer");
pub const KEY: &[u8] = include_bytes!("../datos/ficticia.key");
pub const ID: &str = "4e80345d-917f-40bb-a98f-4a73939343c5";

pub fn fiel() -> Fiel {
    Fiel::new(CER, KEY, CONTRASENA).unwrap()
}

pub fn sobre(encabezado: &str, cuerpo: &str) -> String {
    format!(
        "<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\">\
         <s:Header>{encabezado}</s:Header><s:Body>{cuerpo}</s:Body></s:Envelope>"
    )
}

pub fn token(vence: &str) -> String {
    let u = "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd";
    sobre(
        &format!(
            "<o:Security xmlns:o=\"o\"><u:Timestamp xmlns:u=\"{u}\"><u:Created>{vence}</u:Created>\
             <u:Expires>{vence}</u:Expires></u:Timestamp></o:Security>"
        ),
        "<AutenticaResponse xmlns=\"http://DescargaMasivaTerceros.gob.mx\">\
         <AutenticaResult>eyJ0b2tlbiI6MX0.wrap_subject%3dA</AutenticaResult></AutenticaResponse>",
    )
}

pub fn solicitud(codigo: u32, mensaje: &str) -> String {
    sobre(
        "",
        &format!(
            "<SolicitaDescargaRecibidosResponse xmlns=\"http://DescargaMasivaTerceros.sat.gob.mx\">\
             <SolicitaDescargaRecibidosResult IdSolicitud=\"{ID}\" CodEstatus=\"{codigo}\" \
             Mensaje=\"{mensaje}\"/></SolicitaDescargaRecibidosResponse>"
        ),
    )
}

pub fn verificacion(estado: u32, codigo: u32, paquetes: &[&str]) -> String {
    let ids = paquetes.join("</IdsPaquetes><IdsPaquetes>");
    let paquetes = if ids.is_empty() {
        ids
    } else {
        format!("<IdsPaquetes>{ids}</IdsPaquetes>")
    };
    sobre(
        "",
        &format!(
            "<VerificaSolicitudDescargaResponse xmlns=\"http://DescargaMasivaTerceros.sat.gob.mx\">\
             <VerificaSolicitudDescargaResult CodEstatus=\"5000\" EstadoSolicitud=\"{estado}\" \
             CodigoEstadoSolicitud=\"{codigo}\" NumeroCFDIs=\"12\" Mensaje=\"Solicitud Aceptada\">\
             {paquetes}</VerificaSolicitudDescargaResult></VerificaSolicitudDescargaResponse>"
        ),
    )
}

pub fn paquete(base64: &str) -> String {
    let h = "http://DescargaMasivaTerceros.sat.gob.mx";
    sobre(
        &format!(
            "<h:respuesta CodEstatus=\"5000\" Mensaje=\"Solicitud Aceptada\" xmlns:h=\"{h}\"/>"
        ),
        &format!(
            "<RespuestaDescargaMasivaTercerosSalida xmlns=\"{h}\"><Paquete>{base64}</Paquete>\
             </RespuestaDescargaMasivaTercerosSalida>"
        ),
    )
}

pub fn falla() -> String {
    sobre(
        "",
        "<s:Fault><faultcode>s:Client</faultcode>\
         <faultstring xml:lang=\"en-US\">Token inválido</faultstring></s:Fault>",
    )
}
