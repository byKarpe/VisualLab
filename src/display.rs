//! Detección de pantallas (HDMI, DisplayPort, monitores virtuales) para la
//! salida limpia a pantalla completa o ventana sin bordes.

use std::sync::mpsc::{self, Receiver};

/// Información básica de una pantalla conectada al sistema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorInfo {
    /// Nombre legible para mostrar en la interfaz (ej. «Pantalla 2 (HDMI/DP)»).
    pub label: String,
    /// Identificador del dispositivo del sistema (ej. `\\.\DISPLAY2`).
    pub device: String,
    /// Posición X en el escritorio virtual (píxeles lógicos/físicos).
    pub x: i32,
    /// Posición Y en el escritorio virtual.
    pub y: i32,
    /// Ancho en píxeles.
    pub width: u32,
    /// Alto en píxeles.
    pub height: u32,
    /// Indica si es el monitor principal de Windows.
    pub primary: bool,
}

impl MonitorInfo {
    /// Descripción compacta con resolución y coordenadas.
    #[must_use]
    pub fn summary(&self) -> String {
        let tag = if self.primary { " · Principal" } else { "" };
        format!(
            "{} ({}×{} @ {},{}{tag})",
            self.label, self.width, self.height, self.x, self.y
        )
    }
}

/// Pantalla por defecto si aún no se han consultado los monitores del sistema.
#[must_use]
pub fn default_monitors() -> Vec<MonitorInfo> {
    vec![MonitorInfo {
        label: "Pantalla 1".to_owned(),
        device: "PRIMARY".to_owned(),
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
        primary: true,
    }]
}

/// Consulta las pantallas conectadas en segundo plano para no bloquear la UI.
#[must_use]
pub fn detect_monitors_async() -> Receiver<Vec<MonitorInfo>> {
    let (tx, rx) = mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("display-detect".to_owned())
        .spawn(move || {
            let monitors = detect_monitors_sync();
            let _ = tx.send(monitors);
        });
    rx
}

/// Enumera las pantallas del sistema de forma síncrona.
#[must_use]
pub fn detect_monitors_sync() -> Vec<MonitorInfo> {
    #[cfg(windows)]
    {
        if let Some(list) = detect_windows_monitors()
            && !list.is_empty()
        {
            return list;
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(list) = detect_linux_monitors()
            && !list.is_empty()
        {
            return list;
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(list) = detect_macos_monitors()
            && !list.is_empty()
        {
            return list;
        }
    }
    default_monitors()
}

#[cfg(target_os = "linux")]
fn detect_linux_monitors() -> Option<Vec<MonitorInfo>> {
    let output = std::process::Command::new("xrandr")
        .arg("--query")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Some(parse_xrandr_output(&stdout))
}

#[cfg(target_os = "macos")]
fn detect_macos_monitors() -> Option<Vec<MonitorInfo>> {
    let script = concat!(
        "ObjC.import('AppKit'); ",
        "var screens = $.NSScreen.screens; ",
        "var out = []; ",
        "for (var i = 0; i < screens.count; i++) { ",
        "  var s = screens.objectAtIndex(i); ",
        "  var f = s.frame; ",
        "  out.push('DISPLAY' + (i+1) + '|' + Math.round(f.origin.x) + '|' + Math.round(f.origin.y) + '|' + Math.round(f.size.width) + '|' + Math.round(f.size.height) + '|' + (i === 0)); ",
        "} ",
        "out.join('\\n');"
    );
    let output = std::process::Command::new("osascript")
        .args(["-l", "JavaScript", "-e", script])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Some(parse_monitor_lines(&stdout))
}

/// Parsea la salida de `xrandr --query` en Linux (pantallas conectadas con geometría `WxH+X+Y`).
#[must_use]
pub fn parse_xrandr_output(raw: &str) -> Vec<MonitorInfo> {
    let mut result = Vec::new();
    for line in raw.lines() {
        let mut tokens = line.split_whitespace();
        let Some(device) = tokens.next() else {
            continue;
        };
        if tokens.next() != Some("connected") {
            continue;
        }
        let mut primary = false;
        let mut geom = None;
        for token in tokens {
            if token == "primary" {
                primary = true;
                continue;
            }
            if let Some(parsed) = parse_xrandr_geom(token) {
                geom = Some(parsed);
                break;
            }
        }
        let Some((width, height, x, y)) = geom else {
            continue;
        };
        if width == 0 || height == 0 {
            continue;
        }
        let index = result.len() + 1;
        result.push(MonitorInfo {
            label: format!("Pantalla {index} ({device})"),
            device: device.to_owned(),
            x,
            y,
            width,
            height,
            primary,
        });
    }
    result
}

fn parse_xrandr_geom(token: &str) -> Option<(u32, u32, i32, i32)> {
    let mut parts = token.split('+');
    let dims = parts.next()?;
    let x = parts.next()?.parse::<i32>().ok()?;
    let y = parts.next()?.parse::<i32>().ok()?;
    let mut wh = dims.split('x');
    let w = wh.next()?.parse::<u32>().ok()?;
    let h = wh.next()?.parse::<u32>().ok()?;
    Some((w, h, x, y))
}

#[cfg(windows)]
fn detect_windows_monitors() -> Option<Vec<MonitorInfo>> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let script = concat!(
        "Add-Type -AssemblyName System.Windows.Forms; ",
        "[System.Windows.Forms.Screen]::AllScreens | ForEach-Object { ",
        "$b = $_.Bounds; ",
        "Write-Output ($_.DeviceName + '|' + $b.X + '|' + $b.Y + '|' + $b.Width + '|' + $b.Height + '|' + $_.Primary) ",
        "}"
    );
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    Some(parse_monitor_lines(&stdout))
}

/// Parsea líneas con el formato `device|x|y|w|h|primary`.
#[must_use]
pub fn parse_monitor_lines(raw: &str) -> Vec<MonitorInfo> {
    let mut result = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split('|').collect();
        if parts.len() != 6 {
            continue;
        }
        let Ok(x) = parts[1].trim().parse::<i32>() else {
            continue;
        };
        let Ok(y) = parts[2].trim().parse::<i32>() else {
            continue;
        };
        let Ok(width) = parts[3].trim().parse::<u32>() else {
            continue;
        };
        let Ok(height) = parts[4].trim().parse::<u32>() else {
            continue;
        };
        if width == 0 || height == 0 {
            continue;
        }
        let primary = parts[5].trim().eq_ignore_ascii_case("true");
        let index = result.len() + 1;
        let device = parts[0].trim().to_owned();
        let label = format!("Pantalla {index}");
        result.push(MonitorInfo {
            label,
            device,
            x,
            y,
            width,
            height,
            primary,
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_monitor_lines_extracts_multiple_displays() {
        let sample = "\\\\.\\DISPLAY1|0|0|1920|1080|True\n\
                      \\\\.\\DISPLAY2|1920|0|1280|720|False\n\
                      invalid line\n";
        let list = parse_monitor_lines(sample);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].label, "Pantalla 1");
        assert!(list[0].primary);
        assert_eq!((list[0].width, list[0].height), (1920, 1080));
        assert_eq!(list[1].label, "Pantalla 2");
        assert!(!list[1].primary);
        assert_eq!((list[1].x, list[1].y), (1920, 0));
    }

    #[test]
    fn parse_monitor_lines_ignores_zero_dimensions() {
        let sample = "\\\\.\\DISPLAY1|0|0|0|1080|True\n";
        assert!(parse_monitor_lines(sample).is_empty());
    }

    #[test]
    fn parse_xrandr_output_extracts_connected_displays() {
        let sample = "Screen 0: minimum 320 x 200, current 3200 x 1080\n\
                      eDP-1 connected primary 1920x1080+0+0 (normal) 344mm x 194mm\n\
                      HDMI-1 connected 1280x720+1920+0 (normal) 527mm x 296mm\n\
                      DP-1 disconnected (normal)\n";
        let list = parse_xrandr_output(sample);
        assert_eq!(list.len(), 2);
        assert!(list[0].primary);
        assert_eq!((list[0].width, list[0].height), (1920, 1080));
        assert_eq!(list[1].device, "HDMI-1");
        assert!(!list[1].primary);
        assert_eq!((list[1].x, list[1].y), (1920, 0));
    }
}
