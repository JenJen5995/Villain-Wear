//! Vertex-buffer refresh shim for PengVIn and Windows VODKA 0.8.1.
//!
//! PengVIn is told of every Villain Wear write by `mem::write_bytes` (the host's title-write notice,
//! which stages the bytes for the card's copy of placed chunks), so no separate refresh is needed on Linux.
//! On Windows, `face_refresh::mesh_written` submits the dirty region to the renderer.

pub fn refresh(addr: usize, len: usize) -> bool {
    #[cfg(target_os = "windows")]
    {
        crate::face_refresh::mesh_written(addr, len)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (addr, len);
        true
    }
}
