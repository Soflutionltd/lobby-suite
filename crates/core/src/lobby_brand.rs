//! Lobby Suite brand mapping shared between `build.rs` and `hosted_catalog.rs`.
//!
//! Keeps display names and editorial copy aligned with the Lobby Suite identity while
//! preserving upstream technical install identities (`id`, `repo`, `bundle`, `mac_bundle_name`,
//! `former_names`) so installed apps are detected and updated without disruption.

/// Apps intentionally excluded from Lobby Suite (replaced by Courly).
pub fn is_excluded(id: &str) -> bool {
    id == "mailcraft"
}

/// Maps an upstream app id + name to its Lobby Suite display name.
pub fn display_name(id: &str, upstream_name: &str) -> String {
    let mapped = match id {
        "photocraft" => Some("PhotoPilot"),
        "lightcraft" => Some("PhotoLight Lobby"),
        "pdfcraft" => Some("PDF Lobby"),
        "vectorcraft" => Some("Vector Lobby"),
        "filmcraft" => Some("Film Lobby"),
        "effectcraft" => Some("Effect Lobby"),
        "anicraft" => Some("Ani Lobby"),
        "designcraft" => Some("Design Lobby"),
        "figcraft" => Some("Fig Lobby"),
        "wordcraft" => Some("Word Lobby"),
        "soundcraft" => Some("Sound Lobby"),
        "deckcraft" => Some("Deck Lobby"),
        "cadcraft" => Some("CAD Lobby"),
        "gridcraft" => Some("Grid Lobby"),
        "texturecraft" => Some("Texture Lobby"),
        "materialcraft" => Some("Material Lobby"),
        "craft-anything" => Some("Lobby Anything"),
        "stencilcraft" => Some("Stencil Lobby"),
        "loopcraft" => Some("Loop Lobby"),
        "solidcraft" => Some("Solid Lobby"),
        "notecraft" => Some("Note Lobby"),
        _ => None,
    };
    if let Some(name) = mapped {
        return name.to_owned();
    }
    if let Some(prefix) = upstream_name.strip_suffix("Craft")
        && !prefix.is_empty()
    {
        return format!("{prefix} Lobby");
    }
    if let Some(suffix) = upstream_name.strip_prefix("Craft ")
        && !suffix.is_empty()
    {
        return format!("Lobby {suffix}");
    }
    upstream_name.to_owned()
}

/// Rewrites upstream `*Craft` / `ArtCraft` editorial copy to Lobby Suite names.
pub fn rebrand_copy(text: &str) -> String {
    const REPLACEMENTS: [(&str, &str); 26] = [
        ("ArtCraft Launcher", "Lobby Suite"),
        ("Craft App Suite", "Lobby Suite"),
        ("Craft Anything", "Lobby Anything"),
        ("PhotoCraft", "PhotoPilot"),
        ("LightCraft", "PhotoLight Lobby"),
        ("PdfCraft", "PDF Lobby"),
        ("PDFCraft", "PDF Lobby"),
        ("VectorCraft", "Vector Lobby"),
        ("FilmCraft", "Film Lobby"),
        ("EffectCraft", "Effect Lobby"),
        ("AniCraft", "Ani Lobby"),
        ("DesignCraft", "Design Lobby"),
        ("FigCraft", "Fig Lobby"),
        ("WordCraft", "Word Lobby"),
        ("SoundCraft", "Sound Lobby"),
        ("DeckCraft", "Deck Lobby"),
        ("CADCraft", "CAD Lobby"),
        ("CadCraft", "CAD Lobby"),
        ("GridCraft", "Grid Lobby"),
        ("TextureCraft", "Texture Lobby"),
        ("MaterialCraft", "Material Lobby"),
        ("StencilCraft", "Stencil Lobby"),
        ("LoopCraft", "Loop Lobby"),
        ("SolidCraft", "Solid Lobby"),
        ("NoteCraft", "Note Lobby"),
        ("ArtCraft", "Lobby Suite"),
    ];
    let mut out = text.to_owned();
    for (from, to) in REPLACEMENTS {
        if out.contains(from) {
            out = out.replace(from, to);
        }
    }
    out
}
