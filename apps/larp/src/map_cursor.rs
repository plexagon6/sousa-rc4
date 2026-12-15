//! Pause-map cursor alignment for the virtual HUD at native ultrawide output
//! (screen-edges layout, UI root at 4K height: 5160x2160 at 3440x1440).
//!
//! Ported from larp-amd's `ultrawide.rs` (itself from ReVIctory `resolution.rs`,
//! GPL-3.0-or-later). The title keeps the map cursor as a normalised position
//! (`+0xA8`) and as a UI-space position (`+0x140`); stock code reads the latter
//! as output pixels, which is only right when the UI root is the output size.
//! These patches make every picking site (hover, marker click, waypoint
//! unproject) use the normalised cursor times the map's size, and give the
//! drawn cursor the UI-root transform. Every patch checks its exact stock bytes first.

struct Site {
    at: usize,
    what: &'static str,
    bytes: &'static [u8],
}

/// `rel32` from the end of an instruction at image offset `next` to `to`.
fn rel(to: usize, next: usize) -> [u8; 4] {
    ((to as i64 - next as i64) as i32).to_le_bytes()
}

/// Pause-map cursor alignment sites (reticle, hover picking, waypoint clicks).
const MAP_CURSOR_SET_PROP: usize = 0x0232_47B0;
const MAP_CURSOR_RSI_HELPER_OFF: usize = 0x0b;
const MAP_CURSOR_RDI_HELPER_OFF: usize = 0x15;
const MAP_CURSOR_RCX_XMM6_HELPER_OFF: usize = 0x26;
const MAP_CURSOR_DATA_WH_OFF: usize = 0x40;
const MAP_CURSOR_PX_TO_UI_OFF: usize = 0x12;

const MAP_CURSOR_NORM: Site = Site {
    at: 0x0232_4330,
    what: "pause-map cursor normalized getter and physical helpers",
    bytes: &[
        0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30, 0x48, 0x89, 0xcf, 0x48, 0x8b, 0x49, 0x30, 0x48,
        0x89, 0xd6, 0xe8, 0x7a, 0x00, 0x00, 0x00, 0x48, 0x8d, 0x5c, 0x24, 0x28, 0x48, 0x89, 0xc1,
        0x48, 0x89, 0xda, 0xe8, 0xea, 0x64, 0xfb, 0xff, 0xc5, 0xfb, 0x10, 0x87, 0x40, 0x01, 0x00,
        0x00, 0xc5, 0xfb, 0x10, 0x0b, 0xc5, 0xf8, 0x5e, 0xc1, 0xc5, 0xf8, 0x13, 0x06, 0x48, 0x83,
        0xc4, 0x30, 0x5b, 0x5f, 0x5e, 0xc3, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc, 0xcc,
        0xcc, 0xcc, 0xcc, 0xcc, 0xcc,
    ],
};
const MAP_CURSOR_NORM_TO_PX: Site = Site {
    at: 0x0232_4770,
    what: "pause-map cursor norm-to-px and safezone UI transform",
    bytes: &[
        0x56, 0x57, 0x53, 0x48, 0x83, 0xec, 0x30, 0x4c, 0x89, 0xc6, 0x48, 0x89, 0xd7, 0xe8, 0x3e,
        0xfc, 0xff, 0xff, 0x48, 0x8d, 0x5c, 0x24, 0x28, 0x48, 0x89, 0xc1, 0x48, 0x89, 0xda, 0xe8,
        0xae, 0x60, 0xfb, 0xff, 0xc5, 0xfb, 0x10, 0x06, 0xc5, 0xfb, 0x10, 0x0b, 0xc5, 0xf0, 0x59,
        0xc0, 0xc5, 0xf8, 0x13, 0x07, 0x48, 0x83, 0xc4, 0x30, 0x5b, 0x5f, 0x5e, 0xc3, 0xcc, 0xcc,
        0xcc, 0xcc, 0xcc, 0xcc,
    ],
};
const MAP_CURSOR_SET_UI: Site = Site {
    at: 0x0232_4701,
    what: "pause-map cursor UI binding transform",
    bytes: &[
        0xc5, 0xfa, 0x10, 0x0b, 0x48, 0x8d, 0xb7, 0x40, 0x01, 0x00, 0x00, 0x48, 0x89, 0xf1, 0xe8,
        0x9c, 0x00, 0x00, 0x00, 0xc5, 0xfa, 0x10, 0x4b, 0x04, 0x48, 0x8d, 0x8f, 0x44, 0x01, 0x00,
        0x00, 0xe8, 0x8b, 0x00, 0x00, 0x00,
    ],
};
const MAP_CURSOR_PASS_PHYS: Site = Site {
    at: 0x0232_474A,
    what: "pause-map cursor physical handoff",
    bytes: &[0xc5, 0xfb, 0x10, 0x06],
};
const MAP_CURSOR_GET_PHYS: Site = Site {
    at: 0x0232_40FA,
    what: "pause-map cursor physical getter",
    bytes: &[0xc5, 0xfb, 0x10, 0x87, 0x40, 0x01, 0x00, 0x00],
};
const MAP_CURSOR_UNPROJECT_PHYS: Site = Site {
    at: 0x0232_4F1D,
    what: "pause-map cursor physical unproject",
    bytes: &[0xc5, 0xfb, 0x10, 0x87, 0x40, 0x01, 0x00, 0x00],
};
const MAP_CURSOR_HOVER_PHYS: Site = Site {
    at: 0x0232_2FEC,
    what: "pause-map cursor physical hover",
    bytes: &[0xc5, 0xfb, 0x10, 0x86, 0x40, 0x01, 0x00, 0x00],
};
const MAP_CURSOR_MARKER_PHYS: Site = Site {
    at: 0x0232_415D,
    what: "pause-map cursor physical marker click",
    bytes: &[0xc5, 0xfb, 0x10, 0xb1, 0x40, 0x01, 0x00, 0x00],
};

fn map_cursor_ui_transform(width: u32, height: u32) -> Option<(f32, f32, f32)> {
    let scale = (width as f32 / 3840.0).min(height as f32 / 2160.0);
    let inv_scale = 1.0f32 / scale;
    let off_x = 1920.0 - (width as f32) * 0.5 * inv_scale;
    let off_y = 1080.0 - (height as f32) * 0.5 * inv_scale;
    if (inv_scale - 1.0).abs() <= 1e-4 && off_x.abs() <= 1e-2 && off_y.abs() <= 1e-2 {
        return None;
    }
    Some((inv_scale, off_x, off_y))
}

fn map_cursor_norm_code(width: u32, height: u32) -> Vec<u8> {
    let at = MAP_CURSOR_NORM.at;
    let data_wh = at + MAP_CURSOR_DATA_WH_OFF;
    let mut c = Vec::with_capacity(MAP_CURSOR_NORM.bytes.len());
    c.extend([0x48, 0x8b, 0x81, 0xa8, 0x00, 0x00, 0x00]); // mov rax, [rcx+0xa8]
    c.extend([0x48, 0x89, 0x02]); // mov [rdx], rax
    c.push(0xc3); // ret
    assert_eq!(c.len(), MAP_CURSOR_RSI_HELPER_OFF);
    c.extend([0xc5, 0xfb, 0x10, 0x86, 0xa8, 0x00, 0x00, 0x00]); // vmovsd xmm0, [rsi+0xa8]
    c.extend([0xeb, 0x08]); // jmp +8
    assert_eq!(c.len(), MAP_CURSOR_RDI_HELPER_OFF);
    c.extend([0xc5, 0xfb, 0x10, 0x87, 0xa8, 0x00, 0x00, 0x00]); // vmovsd xmm0, [rdi+0xa8]
    c.extend([0xc5, 0xf8, 0x59, 0x05]); // vmulps xmm0, xmm0, [rip+data_wh]
    c.extend(rel(data_wh, at + c.len() + 4));
    c.push(0xc3); // ret
    assert_eq!(c.len(), MAP_CURSOR_RCX_XMM6_HELPER_OFF);
    c.extend([0xc5, 0xfb, 0x10, 0xb1, 0xa8, 0x00, 0x00, 0x00]); // vmovsd xmm6, [rcx+0xa8]
    c.extend([0xc5, 0xc8, 0x59, 0x35]); // vmulps xmm6, xmm6, [rip+data_wh]
    c.extend(rel(data_wh, at + c.len() + 4));
    c.push(0xc3); // ret
    assert!(c.len() <= MAP_CURSOR_DATA_WH_OFF);
    c.resize(MAP_CURSOR_DATA_WH_OFF, 0xcc);
    c.extend((width as f32).to_le_bytes());
    c.extend((height as f32).to_le_bytes());
    c.extend(0.0f32.to_le_bytes());
    c.extend(0.0f32.to_le_bytes());
    assert_eq!(c.len(), MAP_CURSOR_NORM.bytes.len());
    c
}

fn map_cursor_norm_to_px_code(inv_scale: f32, off_x: f32, off_y: f32) -> Vec<u8> {
    let at = MAP_CURSOR_NORM_TO_PX.at;
    let data_wh_target = MAP_CURSOR_NORM.at + MAP_CURSOR_DATA_WH_OFF;
    let data_scale = at + 0x30;
    let data_off = at + 0x38;
    let mut c = Vec::with_capacity(MAP_CURSOR_NORM_TO_PX.bytes.len());
    c.extend([0xc4, 0xc1, 0x7b, 0x10, 0x00]); // vmovsd xmm0, [r8]
    c.extend([0xc5, 0xf8, 0x59, 0x05]); // vmulps xmm0, xmm0, [rip+data_wh_target]
    c.extend(rel(data_wh_target, at + c.len() + 4));
    c.extend([0xc5, 0xfb, 0x11, 0x02]); // vmovsd [rdx], xmm0
    c.push(0xc3); // ret
    assert_eq!(c.len(), MAP_CURSOR_PX_TO_UI_OFF);
    c.extend([0xc5, 0xfb, 0x10, 0x0b]); // vmovsd xmm1, [rbx]
    c.extend([0xc5, 0xf0, 0x59, 0x0d]); // vmulps xmm1, xmm1, [rip+data_scale]
    c.extend(rel(data_scale, at + c.len() + 4));
    c.extend([0xc5, 0xfb, 0x10, 0x15]); // vmovsd xmm2, [rip+data_off]
    c.extend(rel(data_off, at + c.len() + 4));
    c.extend([0xc5, 0xf0, 0x58, 0xca]); // vaddps xmm1, xmm1, xmm2
    c.extend([0xc5, 0xfb, 0x11, 0x4b, 0xf8]); // vmovsd [rbx-8], xmm1
    c.push(0xc3); // ret
    assert_eq!(c.len(), 0x30);
    c.extend(inv_scale.to_le_bytes());
    c.extend(inv_scale.to_le_bytes());
    c.extend(off_x.to_le_bytes());
    c.extend(off_y.to_le_bytes());
    assert_eq!(c.len(), MAP_CURSOR_NORM_TO_PX.bytes.len());
    c
}

fn map_cursor_set_ui_code() -> Vec<u8> {
    let at = MAP_CURSOR_SET_UI.at;
    let px_to_ui = MAP_CURSOR_NORM_TO_PX.at + MAP_CURSOR_PX_TO_UI_OFF;
    let mut c = Vec::with_capacity(MAP_CURSOR_SET_UI.bytes.len());
    c.push(0xe8);
    c.extend(rel(px_to_ui, at + c.len() + 4));
    c.extend([0x48, 0x8d, 0xb7, 0x40, 0x01, 0x00, 0x00]); // lea rsi, [rdi+0x140]
    c.extend([0x48, 0x89, 0xf1]); // mov rcx, rsi
    c.push(0xe8);
    c.extend(rel(MAP_CURSOR_SET_PROP, at + c.len() + 4));
    c.extend([0xc5, 0xfa, 0x10, 0x4b, 0xfc]); // vmovss xmm1, [rbx-4]
    c.extend([0x48, 0x8d, 0x4e, 0x04]); // lea rcx, [rsi+4]
    c.push(0xe8);
    c.extend(rel(MAP_CURSOR_SET_PROP, at + c.len() + 4));
    c.resize(MAP_CURSOR_SET_UI.bytes.len(), 0x90);
    c
}

fn map_cursor_call_phys_code(site_at: usize, helper_target: usize) -> Vec<u8> {
    let mut c = Vec::with_capacity(8);
    c.push(0xe8);
    c.extend(rel(helper_target, site_at + 5));
    c.extend([0x90, 0x90, 0x90]);
    c
}

fn apply_site(base: usize, site: &Site, replacement: &[u8]) -> bool {
    // SAFETY: called on the mapped retail image before any title thread runs;
    // `larp_loader::patch` verifies exact expected bytes before writing.
    match unsafe { larp_loader::patch(base + site.at, site.bytes, replacement) } {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!("map cursor: {} at title+{:#x} not patched: {e}", site.what, site.at);
            false
        }
    }
}

/// Which pixels the picking sites work in. The map camera keeps the virtual HUD's
/// stage size (5160x2160 at 3440x1440), so by default the cursor is `normalised *
/// stage` and the UI position is that minus the centring offset (the UI root is
/// laid out around a 3840x2160 centre). `LARP_MAP_CURSOR_SPACE=output` uses
/// `normalised * output size` instead (larp-amd's choice, where the map is the
/// output size), for a map that is off by a constant factor with the default.
fn cursor_space_is_output() -> bool {
    std::env::var("LARP_MAP_CURSOR_SPACE").is_ok_and(|v| v.trim().eq_ignore_ascii_case("output"))
}

/// Patches the pause-map cursor for an output `(w, h)` whose UI root is
/// `stage` (`(w * 2160 / h, 2160)`). Returns true only if every site was
/// patched, so the caller keeps its own hover correction otherwise. Nothing is
/// half-applied when a site's bytes differ: sites are checked before any is
/// written.
pub fn apply(base: usize, (w, h): (u32, u32), stage: (u32, u32)) -> bool {
    let (wh, (inv_scale, off_x, off_y)) = if cursor_space_is_output() {
        let Some(t) = map_cursor_ui_transform(w, h) else { return false };
        ((w, h), t)
    } else {
        let (sw, sh) = (stage.0 as f32, stage.1 as f32);
        (stage, (1.0f32, 1920.0 - sw * 0.5, 1080.0 - sh * 0.5))
    };
    let rdi_helper = MAP_CURSOR_NORM.at + MAP_CURSOR_RDI_HELPER_OFF;
    let rsi_helper = MAP_CURSOR_NORM.at + MAP_CURSOR_RSI_HELPER_OFF;
    let rcx_xmm6_helper = MAP_CURSOR_NORM.at + MAP_CURSOR_RCX_XMM6_HELPER_OFF;
    let plan: Vec<(&Site, Vec<u8>)> = vec![
        (&MAP_CURSOR_NORM, map_cursor_norm_code(wh.0, wh.1)),
        (&MAP_CURSOR_NORM_TO_PX, map_cursor_norm_to_px_code(inv_scale, off_x, off_y)),
        (&MAP_CURSOR_SET_UI, map_cursor_set_ui_code()),
        (&MAP_CURSOR_PASS_PHYS, vec![0xc5, 0xfb, 0x10, 0x03]),
        (&MAP_CURSOR_GET_PHYS, map_cursor_call_phys_code(MAP_CURSOR_GET_PHYS.at, rdi_helper)),
        (&MAP_CURSOR_UNPROJECT_PHYS, map_cursor_call_phys_code(MAP_CURSOR_UNPROJECT_PHYS.at, rdi_helper)),
        (&MAP_CURSOR_HOVER_PHYS, map_cursor_call_phys_code(MAP_CURSOR_HOVER_PHYS.at, rsi_helper)),
        (&MAP_CURSOR_MARKER_PHYS, map_cursor_call_phys_code(MAP_CURSOR_MARKER_PHYS.at, rcx_xmm6_helper)),
    ];
    for (site, _) in &plan {
        // SAFETY: reads mapped title code of the retail image.
        let now = unsafe { std::slice::from_raw_parts((base + site.at) as *const u8, site.bytes.len()) };
        if now != site.bytes {
            tracing::warn!("map cursor: {} at title+{:#x} differs from the retail bytes; not patched", site.what, site.at);
            return false;
        }
    }
    let ok = plan.iter().filter(|(site, code)| apply_site(base, site, code)).count();
    tracing::info!(
        "map cursor: pause-map cursor patches applied ({ok}/{} sites), picking in {} pixels ({}x{})",
        plan.len(),
        if cursor_space_is_output() { "output" } else { "stage" },
        wh.0,
        wh.1
    );
    ok == plan.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_cursor_transform_3440x1440() {
        let (inv, ox, oy) = map_cursor_ui_transform(3440, 1440).unwrap();
        assert!((inv - 1.5).abs() < 1e-4);
        assert!((ox - (-660.0)).abs() < 1e-2);
        assert!(oy.abs() < 1e-2);
        assert_eq!(map_cursor_norm_code(3440, 1440).len(), MAP_CURSOR_NORM.bytes.len());
        assert_eq!(map_cursor_norm_to_px_code(inv, ox, oy).len(), MAP_CURSOR_NORM_TO_PX.bytes.len());
        assert_eq!(map_cursor_set_ui_code().len(), MAP_CURSOR_SET_UI.bytes.len());
    }

    #[test]
    fn plain_16_9_needs_no_transform() {
        assert!(map_cursor_ui_transform(3840, 2160).is_none());
    }
}
