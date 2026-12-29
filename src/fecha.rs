use crate::FechaInvalida;
use std::{
    fmt,
    str::FromStr,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Una fecha con hora, sin zona horaria. Se escribe como `2026-12-31T23:59:59`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FechaHora {
    anio: u16,
    /// Mes, día, hora, minuto y segundo.
    resto: [u8; 5],
}

impl FechaHora {
    /// Crea una fecha con hora.
    ///
    /// # Errors
    ///
    /// Si la fecha o la hora no existen.
    pub fn new(
        (anio, mes, dia): (u16, u8, u8),
        (hora, minuto, segundo): (u8, u8, u8),
    ) -> Result<Self, FechaInvalida> {
        let bisiesto =
            anio.is_multiple_of(4) && (!anio.is_multiple_of(100) || anio.is_multiple_of(400));
        let dias = match mes {
            4 | 6 | 9 | 11 => 30,
            2 if bisiesto => 29,
            2 => 28,
            1..=12 => 31,
            _ => 0,
        };
        let existe = anio <= 9999 && (1..=dias).contains(&dia);
        if existe && hora < 24 && minuto < 60 && segundo < 60 {
            Ok(Self {
                anio,
                resto: [mes, dia, hora, minuto, segundo],
            })
        } else {
            Err(FechaInvalida(()))
        }
    }

    /// El instante, si la fecha es UTC. No existe antes de 1970.
    pub(crate) fn como_utc(self) -> Option<SystemTime> {
        let [mes, dia, hora, minuto, segundo] = self.resto.map(u64::from);
        // Con el año a partir de marzo, el día extra queda al final.
        let mes = (mes + 9) % 12;
        let anio = u64::from(self.anio) - mes / 10;
        let dias = anio * 365 + anio / 4 - anio / 100 + anio / 400 + (mes * 306 + 5) / 10 + dia - 1;
        let segundos = dias.checked_sub(719_468)? * 86_400 + hora * 3600 + minuto * 60 + segundo;
        Some(UNIX_EPOCH + Duration::from_secs(segundos))
    }
}

/// Escribe un instante en UTC, como lo pide la autenticación.
pub(crate) fn utc(instante: SystemTime) -> String {
    let segundos = instante
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let (dias, hoy) = (segundos / 86_400 + 719_468, segundos % 86_400);
    // Algoritmo de Howard Hinnant, con años que empiezan en marzo.
    let era = dias / 146_097;
    let dia_era = dias % 146_097;
    let anio_era = (dia_era - dia_era / 1460 + dia_era / 36_524 - dia_era / 146_096) / 365;
    let dia_anio = dia_era - (365 * anio_era + anio_era / 4 - anio_era / 100);
    let mes = (5 * dia_anio + 2) / 153;
    let dia = dia_anio - (153 * mes + 2) / 5 + 1;
    let (mes, siguiente) = if mes < 10 { (mes + 3, 0) } else { (mes - 9, 1) };
    let anio = era * 400 + anio_era + siguiente;
    let (hora, minuto, segundo) = (hoy / 3600, hoy / 60 % 60, hoy % 60);
    format!("{anio:04}-{mes:02}-{dia:02}T{hora:02}:{minuto:02}:{segundo:02}.000Z")
}

impl FromStr for FechaHora {
    type Err = FechaInvalida;

    fn from_str(texto: &str) -> Result<Self, Self::Err> {
        let bytes = texto.as_bytes();
        let forma = |(i, b): (usize, &u8)| match i {
            4 | 7 => *b == b'-',
            10 => *b == b'T',
            13 | 16 => *b == b':',
            _ => b.is_ascii_digit(),
        };
        if bytes.len() != 19 || !bytes.iter().enumerate().all(forma) {
            return Err(FechaInvalida(()));
        }
        let par = |i: usize| (bytes[i] - b'0') * 10 + bytes[i + 1] - b'0';
        let anio = u16::from(par(0)) * 100 + u16::from(par(2));
        Self::new((anio, par(5), par(8)), (par(11), par(14), par(17)))
    }
}

impl fmt::Display for FechaHora {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [mes, dia, hora, minuto, segundo] = self.resto;
        write!(
            f,
            "{:04}-{mes:02}-{dia:02}T{hora:02}:{minuto:02}:{segundo:02}",
            self.anio
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{FechaHora, utc};
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn convierte_a_utc_y_de_regreso() {
        for (segundos, texto) in [
            (0, "1970-01-01T00:00:00"),
            (951_782_400, "2000-02-29T00:00:00"),
            (1_798_761_599, "2026-12-31T23:59:59"),
            (4_107_542_400, "2100-03-01T00:00:00"),
        ] {
            let instante = UNIX_EPOCH + Duration::from_secs(segundos);
            assert_eq!(utc(instante), format!("{texto}.000Z"));
            assert_eq!(
                texto.parse::<FechaHora>().unwrap().como_utc(),
                Some(instante)
            );
        }
        // Todos los días de cuatro siglos.
        for dia in 0..146_097 {
            let instante = UNIX_EPOCH + Duration::from_secs(dia * 86_400);
            let texto = utc(instante);
            assert_eq!(
                texto[..19].parse::<FechaHora>().unwrap().como_utc(),
                Some(instante)
            );
        }
        assert_eq!(
            "1969-12-31T23:59:59"
                .parse::<FechaHora>()
                .unwrap()
                .como_utc(),
            None
        );
    }
}
