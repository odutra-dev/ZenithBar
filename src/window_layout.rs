// Physical screen coordinates, including negative origins on secondary monitors.
pub type Bounds = [i32; 4];

pub fn covers_monitor(client: Bounds, monitor: Bounds) -> bool {
    client[0] <= monitor[0]
        && client[1] <= monitor[1]
        && client[2] >= monitor[2]
        && client[3] >= monitor[3]
}

pub fn dock_request(right: bool, width: i32, [left, top, end, bottom]: Bounds) -> Bounds {
    let x = if right { end - width } else { left };
    [x, top, x + width, bottom]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fullscreen_excludes_snapped_maximized_and_other_monitor() {
        let screen = [-1920, 0, 0, 1080];
        assert!(covers_monitor(screen, screen));
        assert!(!covers_monitor([-1920, 0, -960, 1080], screen));
        assert!(!covers_monitor([-1920, 0, 0, 1040], screen));
        assert!(!covers_monitor([0, 0, 1920, 1080], screen));
    }

    #[test]
    fn shell_request_starts_at_physical_edge_even_with_existing_reservation() {
        let screen = [-1920, 0, 0, 1080];
        assert_eq!(dock_request(true, 300, screen), [-300, 0, 0, 1080]);
        assert_eq!(dock_request(false, 300, screen), [-1920, 0, -1620, 1080]);
    }
}
