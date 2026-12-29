//! Fixed local font set, independent of host font discovery and network access.
use blitz_dom::FontContext;
use parley::fontique::{Blob, Collection, CollectionOptions, GenericFamily as G, SourceCache};
use std::sync::{Arc, OnceLock};
macro_rules! font {
    ($file:literal) => {
        &include_bytes!(concat!("../fonts/", $file, ".ttf"))[..]
    };
}
fn build() -> FontContext {
    let mut collection = Collection::new(CollectionOptions {
        shared: false,
        system_fonts: false,
    });
    let mut fonts = Vec::new();
    for data in [
        font!("LiberationSans-Regular"),
        font!("LiberationSans-Italic"),
        font!("LiberationSans-Bold"),
        font!("LiberationSans-BoldItalic"),
        font!("LiberationSerif-Regular"),
        font!("LiberationSerif-Italic"),
        font!("LiberationSerif-Bold"),
        font!("LiberationSerif-BoldItalic"),
        font!("LiberationMono-Regular"),
        font!("LiberationMono-Italic"),
        font!("LiberationMono-Bold"),
        font!("LiberationMono-BoldItalic"),
        font!("NotoSansBengali-Regular"),
        font!("NotoSansDevanagari-Regular"),
        font!("NotoSansArabic-Regular"),
        font!("NotoSansHebrew-Regular"),
        font!("NotoSansThai-Regular"),
    ] {
        let registered = collection.register_fonts(Blob::new(Arc::new(data)), None);
        for (id, _) in registered {
            if !fonts.contains(&id) {
                fonts.push(id)
            }
        }
    }
    for (generic, primary) in [
        (G::Serif, "Liberation Serif"),
        (G::SansSerif, "Liberation Sans"),
        (G::Monospace, "Liberation Mono"),
        (G::SystemUi, "Liberation Sans"),
        (G::Cursive, "Liberation Sans"),
        (G::Fantasy, "Liberation Serif"),
    ] {
        let first = collection.family_id(primary);
        collection.set_generic_families(
            generic,
            first
                .into_iter()
                .chain(fonts.iter().copied().filter(|&f| Some(f) != first)),
        );
    }
    FontContext {
        collection,
        source_cache: SourceCache::new_shared(),
    }
}
pub(super) fn context() -> FontContext {
    static FONTS: OnceLock<FontContext> = OnceLock::new();
    FONTS.get_or_init(build).clone()
}
