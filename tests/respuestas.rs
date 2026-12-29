//! La lectura de las respuestas.
mod comun;

use comun::{ID, sobre};
use proptest::prelude::*;
use sat_descarga_masiva::{CodigoSolicitud, Error, EstadoSolicitud, FechaHora, respuesta};
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn el_token_vence() {
    let token = respuesta::token(&comun::token("2026-12-29T12:00:00.123Z")).unwrap();
    let vence = UNIX_EPOCH + Duration::from_secs(1_798_545_600);
    assert!(token.es_vigente(vence - Duration::from_secs(31)));
    assert!(!token.es_vigente(vence - Duration::from_secs(30)));
}

#[test]
fn un_token_no_puede_alterar_el_encabezado() {
    for malo in ["", "a\"b", "a\r\nX: 1", "a b"] {
        let xml =
            comun::token("2026-12-29T12:00:00Z").replace("eyJ0b2tlbiI6MX0.wrap_subject%3dA", malo);
        assert!(
            matches!(respuesta::token(&xml), Err(Error::Respuesta(_))),
            "{malo:?}"
        );
    }
}

#[test]
fn la_solicitud_devuelve_su_identificador_o_el_rechazo() {
    assert_eq!(
        respuesta::solicitud(&comun::solicitud(5000, "Solicitud Aceptada")).unwrap(),
        ID
    );
    let error = respuesta::solicitud(&comun::solicitud(301, "XML Mal Formado")).unwrap_err();
    assert!(matches!(error, Error::Rechazo { codigo: 301, .. }));
    assert_eq!(error.to_string(), "el SAT respondió 301: XML Mal Formado");
}

#[test]
fn la_verificacion_dice_en_que_va() {
    let lista = respuesta::verificacion(&comun::verificacion(3, 5000, &["A_01", "A_02"])).unwrap();
    assert_eq!(lista.estado(), EstadoSolicitud::Terminada);
    assert_eq!(lista.codigo(), CodigoSolicitud::Aceptada);
    assert_eq!(
        (lista.documentos(), lista.mensaje()),
        (12, "Solicitud Aceptada")
    );
    assert_eq!(lista.paquetes(), ["A_01", "A_02"]);

    let vacia = respuesta::verificacion(&comun::verificacion(5, 5004, &[])).unwrap();
    assert_eq!(vacia.estado(), EstadoSolicitud::Rechazada);
    assert_eq!(vacia.codigo(), CodigoSolicitud::SinInformacion);
    assert_eq!(vacia.paquetes(), [""; 0]);

    let nueva = respuesta::verificacion(&comun::verificacion(9, 5999, &[])).unwrap();
    assert_eq!(nueva.estado(), EstadoSolicitud::Otro(9));
    assert_eq!(nueva.codigo(), CodigoSolicitud::Otro(5999));
    for (estado, pendiente) in [(1, true), (2, true), (3, false), (4, false), (6, false)] {
        let avance = respuesta::verificacion(&comun::verificacion(estado, 5000, &[])).unwrap();
        assert_eq!(avance.estado().esta_pendiente(), pendiente);
    }
}

#[test]
fn el_paquete_se_decodifica() {
    assert_eq!(
        respuesta::paquete(&comun::paquete("UEsD\nBA==")).unwrap(),
        b"PK\x03\x04"
    );
    for malo in ["", "%%%"] {
        assert!(matches!(
            respuesta::paquete(&comun::paquete(malo)),
            Err(Error::Respuesta(_))
        ));
    }
}

#[test]
fn las_fallas_se_reconocen_en_cualquier_operacion() {
    let falla = comun::falla();
    for error in [
        respuesta::token(&falla).unwrap_err(),
        respuesta::solicitud(&falla).unwrap_err(),
        respuesta::verificacion(&falla).unwrap_err(),
        respuesta::paquete(&falla).unwrap_err(),
    ] {
        assert_eq!(
            error.to_string(),
            "el servicio del SAT falló (s:Client): Token inválido"
        );
    }
}

#[test]
fn lo_inesperado_es_un_error_y_no_un_panico() {
    for xml in [
        "",
        "<html/>",
        "Service Unavailable",
        &sobre("", ""),
        &sobre("", "<a/>"),
    ] {
        assert!(
            matches!(respuesta::solicitud(xml), Err(Error::Respuesta(_))),
            "{xml}"
        );
        assert!(
            matches!(respuesta::verificacion(xml), Err(Error::Respuesta(_))),
            "{xml}"
        );
    }
}

#[test]
fn las_fechas_deben_existir() {
    assert!("2028-02-29T00:00:00".parse::<FechaHora>().is_ok());
    for mala in [
        "2026-02-29T00:00:00",
        "2026-01-01",
        "2026-01-01T24:00:00",
        "2026-01-01 00:00:00",
        "ñ026-01-01T00:00:0",
    ] {
        assert!(mala.parse::<FechaHora>().is_err(), "{mala}");
    }
}

proptest! {
    #[test]
    fn ninguna_respuesta_provoca_un_panico(texto in ".{0,120}", corte in 0_usize..700) {
        let recortar = |xml: String| xml.chars().take(corte).collect::<String>();
        let _ = respuesta::token(&comun::token(&texto));
        let _ = respuesta::token(&recortar(comun::token("2026-12-29T12:00:00Z")));
        let _ = respuesta::verificacion(&comun::verificacion(1, 5000, &[&texto]));
        let _ = respuesta::paquete(&comun::paquete(&texto));
        let _ = respuesta::solicitud(&texto);
        let _ = texto.parse::<FechaHora>();
    }
}
