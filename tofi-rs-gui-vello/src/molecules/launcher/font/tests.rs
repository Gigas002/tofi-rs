use super::*;

#[test]
fn generic_sans_and_monospace_map_to_generic_families() {
    let (fams, w, s, wd) = parse_font_description("Sans");
    assert_eq!(
        fams,
        vec![FontFamilyName::Generic(GenericFamily::SansSerif)]
    );
    assert_eq!(w, FontWeight::NORMAL);
    assert_eq!(s, FontStyle::Normal);
    assert_eq!(wd, FontWidth::NORMAL);

    let (fams, _, _, _) = parse_font_description("Monospace");
    assert_eq!(
        fams,
        vec![
            FontFamilyName::Generic(GenericFamily::Monospace),
            FontFamilyName::Generic(GenericFamily::SansSerif),
        ]
    );
}

#[test]
fn pango_weight_style_width_and_trailing_size_are_parsed() {
    let (fams, w, s, wd) = parse_font_description("DejaVu Sans Condensed Bold Italic 14");
    assert_eq!(
        fams,
        vec![
            FontFamilyName::Named(Cow::Borrowed("DejaVu Sans")),
            FontFamilyName::Generic(GenericFamily::SansSerif),
        ]
    );
    assert_eq!(w, FontWeight::BOLD);
    assert_eq!(s, FontStyle::Italic);
    assert_eq!(wd, FontWidth::CONDENSED);
}

#[test]
fn features_parse_pango_and_css_syntaxes() {
    let feats = parse_features("liga 0, smcp, +kern, -calt, \"ss01\" 1, ss02=2, bogus");
    assert_eq!(
        feats,
        vec![
            FontFeature::new(Tag::parse("liga").unwrap(), 0),
            FontFeature::new(Tag::parse("smcp").unwrap(), 1),
            FontFeature::new(Tag::parse("kern").unwrap(), 1),
            FontFeature::new(Tag::parse("calt").unwrap(), 0),
            FontFeature::new(Tag::parse("ss01").unwrap(), 1),
            FontFeature::new(Tag::parse("ss02").unwrap(), 2),
        ]
    );
}

#[test]
fn variations_parse_pango_and_css_syntaxes() {
    let vars = parse_variations("wght 700, wdth=90.5, \"slnt\" -10, invalid, wght NaN");
    assert_eq!(
        vars,
        vec![
            FontVariation::new(Tag::parse("wght").unwrap(), 700.0),
            FontVariation::new(Tag::parse("wdth").unwrap(), 90.5),
            FontVariation::new(Tag::parse("slnt").unwrap(), -10.0),
        ]
    );
}
