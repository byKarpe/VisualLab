//! Fuente bitmap 5×7 para el cartel LED.
//!
//! Cada glifo son 7 filas de 5 bits (bit 4 = columna izquierda). El texto se
//! pliega a mayúsculas ASCII (los acentos se simplifican a su letra base) y se
//! convierte en una tira de celdas de 1 bit por celda que el shader recorre en
//! bucle para hacer el efecto de cartel LED deslizante.

/// Columnas por glifo.
pub const GLYPH_COLS: usize = 5;
/// Filas por glifo.
pub const GLYPH_ROWS: usize = 7;
/// Avance horizontal por carácter (glifo + 1 columna de separación).
pub const CHAR_STEP: usize = 6;
/// Columnas vacías al final de la tira para que el bucle tenga respiro.
pub const LOOP_GAP: usize = 4;
/// Máximo de caracteres aceptados en el cartel.
pub const MAX_CHARS: usize = 64;

/// Pliega un carácter a la variante soportada por la fuente.
#[must_use]
pub fn fold_char(c: char) -> char {
    match c {
        'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'á' | 'à' | 'ä' | 'â' | 'ã' => 'A',
        'É' | 'È' | 'Ë' | 'Ê' | 'é' | 'è' | 'ë' | 'ê' => 'E',
        'Í' | 'Ì' | 'Ï' | 'Î' | 'í' | 'ì' | 'ï' | 'î' => 'I',
        'Ó' | 'Ò' | 'Ö' | 'Ô' | 'Õ' | 'ó' | 'ò' | 'ö' | 'ô' | 'õ' => 'O',
        'Ú' | 'Ù' | 'Ü' | 'Û' | 'ú' | 'ù' | 'ü' | 'û' => 'U',
        'Ñ' | 'ñ' => 'N',
        'Ç' | 'ç' => 'C',
        '¿' => '?',
        '¡' => '!',
        '•' | '∙' | '●' => '·',
        other => other.to_ascii_uppercase(),
    }
}

/// Filas del glifo (5 bits por fila, de arriba abajo).
fn glyph(c: char) -> [u8; GLYPH_ROWS] {
    match c {
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10001, 0b10011, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b01100,
        ],
        ',' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b01100, 0b00100, 0b01000,
        ],
        ':' => [
            0b00000, 0b01100, 0b01100, 0b00000, 0b01100, 0b01100, 0b00000,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        '_' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b11111,
        ],
        '+' => [
            0b00000, 0b00100, 0b00100, 0b11111, 0b00100, 0b00100, 0b00000,
        ],
        '!' => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
        '?' => [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b00000, 0b00100,
        ],
        '/' => [
            0b00001, 0b00010, 0b00010, 0b00100, 0b01000, 0b01000, 0b10000,
        ],
        '·' => [
            0b00000, 0b00000, 0b00000, 0b01110, 0b01110, 0b00000, 0b00000,
        ],
        _ => [0, 0, 0, 0, 0, 0, 0],
    }
}

/// Ancho de la tira en celdas para un texto (incluye el hueco de bucle).
#[must_use]
pub fn strip_columns(text: &str) -> u32 {
    let count = text.chars().take(MAX_CHARS).count();
    (count * CHAR_STEP + LOOP_GAP) as u32
}

/// Construye la tira de bits: `columnas × 7` bytes (0 o 255), fila 0 arriba.
#[must_use]
pub fn build_strip(text: &str) -> (u32, Vec<u8>) {
    let folded: Vec<char> = text.chars().take(MAX_CHARS).map(fold_char).collect();
    let width = folded.len() * CHAR_STEP + LOOP_GAP;
    let mut data = vec![0_u8; width * GLYPH_ROWS];
    for (index, character) in folded.iter().enumerate() {
        let rows = glyph(*character);
        for (row, bits) in rows.iter().enumerate() {
            for col in 0..GLYPH_COLS {
                if (bits >> (GLYPH_COLS - 1 - col)) & 1 == 1 {
                    data[row * width + index * CHAR_STEP + col] = 255;
                }
            }
        }
    }
    (width as u32, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_dimensions_match_columns() {
        assert_eq!(strip_columns("AB"), (2 * CHAR_STEP + LOOP_GAP) as u32);
        let (width, data) = build_strip("AB");
        assert_eq!(width, strip_columns("AB"));
        assert_eq!(data.len(), (width as usize) * GLYPH_ROWS);
    }

    #[test]
    fn letter_a_has_expected_pixels() {
        let (width, data) = build_strip("A");
        let width = width as usize;
        // Fila 0 de la A: 01110 -> columnas 1,2,3 encendidas.
        assert_eq!(&data[0..4], &[0, 255, 255, 255]);
        // Fila 3 (travesaño): 11111 -> 5 columnas encendidas.
        let row3 = 3 * width;
        assert_eq!(&data[row3..row3 + 5], &[255; 5]);
    }

    #[test]
    fn lowercase_and_accents_fold_to_ascii() {
        assert_eq!(fold_char('á'), 'A');
        assert_eq!(fold_char('ñ'), 'N');
        assert_eq!(fold_char('ü'), 'U');
        assert_eq!(fold_char('a'), 'A');
        let (_, lower) = build_strip("a");
        let (_, upper) = build_strip("A");
        assert_eq!(lower, upper);
    }

    #[test]
    fn long_text_is_capped() {
        let text = "A".repeat(MAX_CHARS + 20);
        let (width, _) = build_strip(&text);
        assert_eq!(width, strip_columns(&text));
        assert_eq!(width, (MAX_CHARS * CHAR_STEP + LOOP_GAP) as u32);
    }
}
