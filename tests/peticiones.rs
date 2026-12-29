//! Las peticiones: su contenido y su firma.
mod comun;

use base64::{Engine as _, prelude::BASE64_STANDARD};
use comun::{CER, CONTRASENA, ID, KEY, fiel};
use rsa::{Pkcs1v15Sign, PublicKey, pkcs8::DecodePublicKey};
use sat_descarga_masiva::{
    Consulta, ConsultaInvalida, Contenido, Error, ErrorFiel, Estado, FechaHora, Fiel, Peticion,
    Servicio, TipoComprobante, Token, respuesta,
};
use sha1::{Digest, Sha1};
use std::time::{Duration, UNIX_EPOCH};
use x509_cert::{Certificate, der::Decode, der::Encode};

const DES: &str = " xmlns:des=\"http://DescargaMasivaTerceros.sat.gob.mx\"";

fn token() -> Token {
    respuesta::token(&comun::token("2026-12-29T12:00:00.000Z")).unwrap()
}

fn fecha(texto: &str) -> FechaHora {
    texto.parse().unwrap()
}

fn enero() -> (FechaHora, FechaHora) {
    (fecha("2026-01-01T00:00:00"), fecha("2026-01-31T23:59:59"))
}

fn solicitar(consulta: &Consulta) -> Result<Peticion, Error> {
    Servicio::cfdi().solicitar(&fiel(), &token(), consulta)
}

/// El texto entre dos marcas.
fn entre<'a>(texto: &'a str, desde: &str, hasta: &str) -> &'a str {
    let resto = texto
        .split_once(desde)
        .unwrap_or_else(|| panic!("falta {desde}"))
        .1;
    resto.split_once(hasta).unwrap().0
}

/// Comprueba el resumen del fragmento y la firma con la llave del certificado.
fn verificar_firma(cuerpo: &str, fragmento: &str) {
    let resumen = BASE64_STANDARD.encode(Sha1::digest(fragmento));
    assert_eq!(
        entre(cuerpo, "<DigestValue>", "</DigestValue>"),
        resumen,
        "{fragmento}"
    );

    let firmado = entre(cuerpo, "<SignedInfo>", "</SignedInfo>");
    let firmado =
        format!("<SignedInfo xmlns=\"http://www.w3.org/2000/09/xmldsig#\">{firmado}</SignedInfo>");
    let firma = entre(cuerpo, "<SignatureValue>", "</SignatureValue>");
    let firma = BASE64_STANDARD.decode(firma).unwrap();
    let certificado = Certificate::from_der(CER).unwrap();
    let llave = certificado
        .tbs_certificate()
        .subject_public_key_info()
        .to_der()
        .unwrap();
    let llave = PublicKey::from_public_key_der(&llave).unwrap();
    llave
        .verify(Pkcs1v15Sign::new::<Sha1>(), &Sha1::digest(firmado), &firma)
        .unwrap();
}

/// El elemento de la operación como se firmó: sin la firma y con su espacio de
/// nombres.
fn fragmento(cuerpo: &str, operacion: &str) -> String {
    let contenido = entre(
        cuerpo,
        &format!("<des:{operacion}>"),
        &format!("</des:{operacion}>"),
    );
    let (antes, resto) = contenido.split_once("<Signature ").unwrap();
    let despues = resto.split_once("</Signature>").unwrap().1;
    format!("<des:{operacion}{DES}>{antes}{despues}</des:{operacion}>")
}

#[test]
fn la_autenticacion_firma_su_vigencia() {
    let ahora = UNIX_EPOCH + Duration::from_secs(1_798_545_600);
    let peticion = Servicio::cfdi().autenticar(&fiel(), ahora).unwrap();
    assert_eq!(
        peticion.url(),
        "https://cfdidescargamasivasolicitud.clouda.sat.gob.mx/Autenticacion/Autenticacion.svc"
    );
    let encabezados: Vec<_> = peticion.encabezados().collect();
    assert_eq!(
        encabezados,
        [
            ("Content-Type", "text/xml; charset=utf-8"),
            (
                "SOAPAction",
                "http://DescargaMasivaTerceros.gob.mx/IAutenticacion/Autentica"
            ),
        ]
    );
    let cuerpo = peticion.cuerpo();
    let vigencia = "<u:Created>2026-12-29T12:00:00.000Z</u:Created>\
                    <u:Expires>2026-12-29T12:05:00.000Z</u:Expires>";
    let wsu = "http://docs.oasis-open.org/wss/2004/01/oasis-200401-wss-wssecurity-utility-1.0.xsd";
    assert!(cuerpo.contains(&format!(
        "<u:Timestamp u:Id=\"_0\">{vigencia}</u:Timestamp>"
    )));
    verificar_firma(
        cuerpo,
        &format!("<u:Timestamp xmlns:u=\"{wsu}\" u:Id=\"_0\">{vigencia}</u:Timestamp>"),
    );
    let id = entre(cuerpo, "BinarySecurityToken u:Id=\"", "\"");
    assert!(cuerpo.contains(&format!("<o:Reference URI=\"#{id}\"")));
    roxmltree::Document::parse(cuerpo).unwrap();
}

#[test]
fn los_emitidos_llevan_atributos_en_orden_y_receptores() {
    let (inicio, fin) = enero();
    let consulta = Consulta::emitidos(inicio, fin)
        .contenido(Contenido::Xml)
        .estado(Estado::Vigente)
        .tipo_comprobante(TipoComprobante::Nomina)
        .complemento("nomina12")
        .a_cuenta_de("xexx010101000")
        .contraparte("xaxx010101000")
        .contraparte("Ñ&A010101AB1");
    let peticion = solicitar(&consulta).unwrap();
    let cuerpo = peticion.cuerpo();
    let esperado = format!(
        "<des:SolicitaDescargaEmitidos{DES}><des:solicitud Complemento=\"nomina12\" \
         EstadoComprobante=\"Vigente\" FechaFinal=\"2026-01-31T23:59:59\" \
         FechaInicial=\"2026-01-01T00:00:00\" RfcACuentaTerceros=\"XEXX010101000\" \
         RfcEmisor=\"EFI010101AB1\" RfcSolicitante=\"EFI010101AB1\" TipoComprobante=\"N\" \
         TipoSolicitud=\"CFDI\"><des:RfcReceptores><des:RfcReceptor>XAXX010101000\
         </des:RfcReceptor><des:RfcReceptor>Ñ&amp;A010101AB1</des:RfcReceptor>\
         </des:RfcReceptores></des:solicitud></des:SolicitaDescargaEmitidos>"
    );
    assert_eq!(fragmento(cuerpo, "SolicitaDescargaEmitidos"), esperado);
    verificar_firma(cuerpo, &esperado);
    assert_eq!(
        peticion.encabezados().last(),
        Some((
            "Authorization",
            "WRAP access_token=\"eyJ0b2tlbiI6MX0.wrap_subject%3dA\""
        ))
    );
}

#[test]
fn los_recibidos_llevan_emisor_y_receptor() {
    let (inicio, fin) = enero();
    let consulta = Consulta::recibidos(inicio, fin).contraparte("AAA010101AAA");
    let peticion = solicitar(&consulta).unwrap();
    let esperado = format!(
        "<des:SolicitaDescargaRecibidos{DES}><des:solicitud EstadoComprobante=\"Todos\" \
         FechaFinal=\"2026-01-31T23:59:59\" FechaInicial=\"2026-01-01T00:00:00\" \
         RfcEmisor=\"AAA010101AAA\" RfcReceptor=\"EFI010101AB1\" RfcSolicitante=\"EFI010101AB1\" \
         TipoSolicitud=\"Metadata\"></des:solicitud></des:SolicitaDescargaRecibidos>"
    );
    assert_eq!(
        fragmento(peticion.cuerpo(), "SolicitaDescargaRecibidos"),
        esperado
    );
    verificar_firma(peticion.cuerpo(), &esperado);
}

#[test]
fn las_demas_operaciones_van_firmadas_a_su_direccion() {
    let (servicio, fiel, token) = (Servicio::retenciones(), fiel(), token());
    let folio = servicio
        .solicitar(&fiel, &token, &Consulta::folio(ID))
        .unwrap();
    let verificar = servicio.verificar(&fiel, &token, ID).unwrap();
    let descargar = servicio.descargar(&fiel, &token, "A&\"<>\n_01").unwrap();
    for (peticion, operacion, elemento, url, accion) in [
        (
            folio,
            "SolicitaDescargaFolio",
            format!("solicitud Folio=\"{ID}\""),
            "solicitud.clouda.sat.gob.mx/SolicitaDescargaService.svc",
            "ISolicitaDescargaService/SolicitaDescargaFolio",
        ),
        (
            verificar,
            "VerificaSolicitudDescarga",
            format!("solicitud IdSolicitud=\"{ID}\""),
            "solicitud.clouda.sat.gob.mx/VerificaSolicitudDescargaService.svc",
            "IVerificaSolicitudDescargaService/VerificaSolicitudDescarga",
        ),
        (
            descargar,
            "PeticionDescargaMasivaTercerosEntrada",
            "peticionDescarga IdPaquete=\"A&amp;&quot;&lt;>&#xA;_01\"".to_owned(),
            ".clouda.sat.gob.mx/DescargaMasivaService.svc",
            "IDescargaMasivaTercerosService/Descargar",
        ),
    ] {
        assert_eq!(peticion.url(), format!("https://retendescargamasiva{url}"));
        let accion = format!("http://DescargaMasivaTerceros.sat.gob.mx/{accion}");
        assert!(
            peticion
                .encabezados()
                .any(|e| e == ("SOAPAction", accion.as_str()))
        );
        let cierre = elemento.split(' ').next().unwrap();
        let esperado = format!(
            "<des:{operacion}{DES}><des:{elemento} RfcSolicitante=\"EFI010101AB1\">\
             </des:{cierre}></des:{operacion}>"
        );
        assert_eq!(fragmento(peticion.cuerpo(), operacion), esperado);
        verificar_firma(peticion.cuerpo(), &esperado);
    }
}

#[test]
fn el_certificado_se_identifica_como_espera_el_sat() {
    let peticion = Servicio::cfdi().verificar(&fiel(), &token(), ID).unwrap();
    let cuerpo = peticion.cuerpo();
    // `openssl x509 -serial` escrito en decimal.
    assert_eq!(
        entre(cuerpo, "<X509SerialNumber>", "<"),
        "292233162870206001759766198462772978647764840758"
    );
    assert_eq!(
        entre(cuerpo, "<X509IssuerName>", "<"),
        "CN=AC DE PRUEBA\\2c SIN VALIDEZ,O=EJEMPLO,C=MX,x500UniqueIdentifier=SAT970701NN3"
    );
    let certificado = entre(cuerpo, "<X509Certificate>", "<");
    assert_eq!(BASE64_STANDARD.decode(certificado).unwrap(), CER);
}

#[test]
fn las_reglas_del_servicio_se_revisan_antes_de_firmar() {
    let (inicio, fin) = enero();
    let error = |consulta: Consulta| match solicitar(&consulta) {
        Err(Error::Consulta(motivo)) => motivo,
        otro => panic!("{otro:?}"),
    };
    assert_eq!(
        error(Consulta::emitidos(fin, inicio)),
        ConsultaInvalida::Periodo
    );
    assert_eq!(
        error(Consulta::emitidos(inicio, inicio)),
        ConsultaInvalida::Periodo
    );
    assert_eq!(
        error(Consulta::folio("123")),
        ConsultaInvalida::Folio("123".into())
    );
    let rfc = Consulta::emitidos(inicio, fin).contraparte("NO ES RFC");
    assert_eq!(error(rfc), ConsultaInvalida::Rfc("NO ES RFC".into()));

    let xml = Consulta::recibidos(inicio, fin).contenido(Contenido::Xml);
    assert!(
        solicitar(&xml)
            .unwrap()
            .cuerpo()
            .contains("EstadoComprobante=\"Vigente\"")
    );
    for estado in [Estado::Todos, Estado::Cancelado] {
        assert_eq!(
            error(xml.clone().estado(estado)),
            ConsultaInvalida::XmlRecibidosCancelados
        );
    }

    let varios = |consulta: Consulta, n| {
        (0..n).fold(consulta, |c, i| c.contraparte(format!("AAA010101AA{i}")))
    };
    assert!(solicitar(&varios(Consulta::emitidos(inicio, fin), 5)).is_ok());
    for demasiados in [
        varios(Consulta::emitidos(inicio, fin), 6),
        varios(Consulta::recibidos(inicio, fin), 2),
    ] {
        assert_eq!(error(demasiados), ConsultaInvalida::DemasiadasContrapartes);
    }
}

#[test]
fn abrir_la_efirma_explica_que_fallo() {
    let abrir = |cer, key, contrasena| Fiel::new(cer, key, contrasena).unwrap_err();
    let sello = include_bytes!("datos/sello.cer");
    let otra = include_bytes!("datos/otra.key");
    assert_eq!(abrir(CER, KEY, "incorrecta"), ErrorFiel::Llave);
    assert_eq!(abrir(CER, CER, CONTRASENA), ErrorFiel::Llave);
    assert_eq!(abrir(KEY, KEY, CONTRASENA), ErrorFiel::Certificado);
    assert_eq!(abrir(sello, KEY, CONTRASENA), ErrorFiel::EsSello);
    assert_eq!(abrir(CER, otra, CONTRASENA), ErrorFiel::NoCorresponden);
}

#[test]
fn nada_secreto_aparece_al_imprimir() {
    let fiel = fiel();
    assert_eq!(fiel.rfc(), "EFI010101AB1");
    assert_eq!(format!("{fiel:?}"), "Fiel { rfc: \"EFI010101AB1\", .. }");
    assert!(!format!("{:?}", token()).contains("eyJ"));
    let peticion = Servicio::cfdi().verificar(&fiel, &token(), ID).unwrap();
    assert!(!format!("{peticion:?}").contains("eyJ"));
}

#[test]
fn la_vigencia_del_certificado_se_conoce() {
    let fiel = fiel();
    assert!(!fiel.es_vigente(UNIX_EPOCH));
    assert!(fiel.es_vigente(UNIX_EPOCH + Duration::from_secs(1_830_000_000)));
}
