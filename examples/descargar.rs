//! Descarga los metadatos de las facturas recibidas en un periodo.
//!
//! ```sh
//! EFIRMA_CONTRASENA=… cargo run --example descargar --features cliente -- \
//!     efirma.cer efirma.key 2026-01-01T00:00:00 2026-01-31T23:59:59
//! ```
use sat_descarga_masiva::{Cliente, Consulta, EstadoSolicitud, Fiel, Servicio};
use std::{env, error::Error, fs, thread::sleep, time::Duration};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let argumentos: Vec<_> = env::args().skip(1).collect();
    let [cer, key, inicio, fin] = &argumentos[..] else {
        return Err("uso: descargar <efirma.cer> <efirma.key> <inicio> <fin>".into());
    };
    let fiel = Fiel::new(
        &fs::read(cer)?,
        &fs::read(key)?,
        &env::var("EFIRMA_CONTRASENA")?,
    )?;
    let mut cliente = Cliente::new(Servicio::cfdi(), fiel)?;

    let id = cliente
        .solicitar(&Consulta::recibidos(inicio.parse()?, fin.parse()?))
        .await?;
    println!("Solicitud {id}");
    let avance = loop {
        sleep(Duration::from_secs(300));
        let avance = cliente.verificar(&id).await?;
        println!("{:?}", avance.estado());
        if !avance.estado().esta_pendiente() {
            break avance;
        }
    };
    if avance.estado() != EstadoSolicitud::Terminada {
        return Err(format!("{:?}: {}", avance.codigo(), avance.mensaje()).into());
    }
    for paquete in avance.paquetes() {
        fs::write(format!("{paquete}.zip"), cliente.descargar(paquete).await?)?;
        println!("{paquete}.zip");
    }
    Ok(())
}
