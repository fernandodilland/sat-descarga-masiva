//! El cliente completo contra un servidor local que imita al SAT.
mod comun;

use comun::{ID, fiel};
use sat_descarga_masiva::{Cliente, Consulta, Error, EstadoSolicitud, Servicio};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
    task::JoinHandle,
};

/// Contesta una petición tras otra y devuelve las que recibió.
async fn simulador(respuestas: Vec<(u16, String)>) -> (Servicio, JoinHandle<Vec<String>>) {
    let servidor = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", servidor.local_addr().unwrap());
    let tarea = tokio::spawn(async move {
        let mut recibidas = Vec::new();
        for (estado, cuerpo) in respuestas {
            let (mut conexion, _) = servidor.accept().await.unwrap();
            let mut recibida = Vec::new();
            while !recibida.ends_with(b"</s:Envelope>") {
                assert_ne!(conexion.read_buf(&mut recibida).await.unwrap(), 0);
            }
            let respuesta = format!(
                "HTTP/1.1 {estado} X\r\nLocation: /otra\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{cuerpo}",
                cuerpo.len()
            );
            conexion.write_all(respuesta.as_bytes()).await.unwrap();
            recibidas.push(String::from_utf8(recibida).unwrap());
        }
        recibidas
    });
    (Servicio::personalizado(&*url, &*url), tarea)
}

fn enero() -> Consulta {
    let fecha = |texto: &str| texto.parse().unwrap();
    Consulta::recibidos(fecha("2026-01-01T00:00:00"), fecha("2026-01-31T23:59:59"))
}

#[tokio::test]
async fn hace_los_cuatro_pasos_con_una_sola_sesion() {
    let (servicio, tarea) = simulador(vec![
        (200, comun::token("2999-01-01T00:00:00Z")),
        (200, comun::solicitud(5000, "Solicitud Aceptada")),
        (200, comun::verificacion(3, 5000, &["A_01"])),
        (200, comun::paquete("UEsDBA==")),
    ])
    .await;
    let mut cliente = Cliente::new(servicio, fiel()).unwrap();
    let id = cliente.solicitar(&enero()).await.unwrap();
    assert_eq!(id, ID);
    let avance = cliente.verificar(&id).await.unwrap();
    assert_eq!(avance.estado(), EstadoSolicitud::Terminada);
    let zip = cliente.descargar(&avance.paquetes()[0]).await.unwrap();
    assert!(zip.starts_with(b"PK"));

    let recibidas = tarea.await.unwrap();
    for (peticion, ruta) in recibidas.iter().zip([
        "/Autenticacion/Autenticacion.svc",
        "/SolicitaDescargaService.svc",
        "/VerificaSolicitudDescargaService.svc",
        "/DescargaMasivaService.svc",
    ]) {
        assert!(peticion.starts_with(&format!("POST {ruta} ")), "{peticion}");
    }
    assert!(!recibidas[0].to_lowercase().contains("\r\nauthorization:"));
    assert!(
        recibidas[3]
            .to_lowercase()
            .contains("\r\nauthorization: wrap access_token=\"")
    );
}

#[tokio::test]
async fn abre_otra_sesion_si_la_anterior_vencio() {
    let (servicio, tarea) = simulador(vec![
        (200, comun::token("2020-01-01T00:00:00Z")),
        (200, comun::verificacion(1, 5000, &[])),
        (200, comun::token("2999-01-01T00:00:00Z")),
        (200, comun::verificacion(2, 5000, &[])),
    ])
    .await;
    let mut cliente = Cliente::new(servicio, fiel()).unwrap();
    cliente.verificar(ID).await.unwrap();
    cliente.verificar(ID).await.unwrap();
    assert!(tarea.await.unwrap()[2].contains("Autentica"));
}

#[tokio::test]
async fn distingue_las_fallas_del_servidor() {
    let (servicio, tarea) = simulador(vec![
        (500, comun::falla()),
        (503, "Service Unavailable".into()),
        (302, String::new()),
    ])
    .await;
    let mut cliente = Cliente::new(servicio, fiel()).unwrap();
    assert!(matches!(
        cliente.verificar(ID).await,
        Err(Error::Falla { .. })
    ));
    assert!(matches!(cliente.verificar(ID).await, Err(Error::Http(503))));
    assert!(matches!(cliente.verificar(ID).await, Err(Error::Http(302))));
    tarea.await.unwrap();
    assert!(matches!(
        cliente.verificar(ID).await,
        Err(Error::Transporte(_))
    ));
}
