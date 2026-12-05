// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

//! Component assertions retained from the Python palette tests.
use super::*;

#[test]
fn hue_map_moves_teal_and_salmon_into_the_palette_bands() {
    assert_eq!(hue_map("40A0A0").as_deref(), Some("865A74"));
    assert_eq!(hue_map("C08060").as_deref(), Some("9B8F85"));
}

#[test]
fn recolour_remaps_a_six_digit_theme_value() {
    assert_eq!(
        recolour(r#"<a:srgbClr val="3F656F"/>"#).unwrap(),
        (r#"<a:srgbClr val="66023C"/>"#.into(), 1)
    );
}

/// Fonts: black, blue input, ivory. Fills: none, ivory. Cell formats: black
/// on ivory, blue on ivory, ivory on none. One dxf with ivory text and fill.
fn ivory_styles(fills: &str) -> String {
    format!(
        concat!(
            r#"<styleSheet><fonts count="3"><font><color rgb="FF000000"/></font>"#,
            r#"<font><color rgb="FF0000FF"/></font><font><color rgb="FFFFFFF0"/></font></fonts>"#,
            r#"<fills count="2"><fill><patternFill patternType="none"/></fill>"#,
            r#"<fill><patternFill patternType="solid"><fgColor rgb="FFFFFFF0"/></patternFill></fill>{}</fills>"#,
            r#"<cellXfs count="3"><xf fontId="0" fillId="1"/><xf fontId="1" fillId="1"/><xf fontId="2" fillId="0"/></cellXfs>"#,
            r#"<dxfs count="1"><dxf><font><color rgb="FFFFFFF0"/></font>"#,
            r#"<fill><patternFill><bgColor rgb="FFFFFFF0"/></patternFill></fill></dxf></dxfs></styleSheet>"#,
        ),
        fills
    )
}

#[test]
fn ivory_text_turns_platinum_inputs_platinum_and_grounds_white() {
    let (result, counts) = retire_ivory(&ivory_styles("")).unwrap();
    assert_eq!(counts, [2, 1, 2]);
    assert_eq!(
        result,
        concat!(
            r#"<styleSheet><fonts count="3"><font><color rgb="FF000000"/></font>"#,
            r#"<font><color rgb="FF0000FF"/></font><font><color rgb="FFE5E4E2"/></font></fonts>"#,
            r#"<fills count="3"><fill><patternFill patternType="none"/></fill>"#,
            r#"<fill><patternFill patternType="solid"><fgColor rgb="FFFFFFFF"/></patternFill></fill>"#,
            r#"<fill><patternFill patternType="solid"><fgColor rgb="FFE5E4E2"/></patternFill></fill></fills>"#,
            r#"<cellXfs count="3"><xf fontId="0" fillId="1"/><xf fontId="1" fillId="2"/><xf fontId="2" fillId="0"/></cellXfs>"#,
            r#"<dxfs count="1"><dxf><font><color rgb="FFE5E4E2"/></font>"#,
            r#"<fill><patternFill><bgColor rgb="FFFFFFFF"/></patternFill></fill></dxf></dxfs></styleSheet>"#,
        )
    );
    assert_eq!(retire_ivory(&result).unwrap(), (result, [0, 0, 0]));
}

#[test]
fn ivory_inputs_reuse_an_existing_platinum_fill() {
    let platinum =
        r#"<fill><patternFill patternType="solid"><fgColor rgb="FFE5E4E2"/></patternFill></fill>"#;
    let (result, counts) = retire_ivory(&ivory_styles(platinum)).unwrap();
    assert_eq!(counts, [2, 1, 2]);
    assert!(result.contains(r#"<xf fontId="1" fillId="2"/>"#));
    assert_eq!(
        result.matches("FFE5E4E2\"/></patternFill></fill>").count(),
        1
    );
}

#[test]
fn tab_colours_follow_the_module_roles() {
    for (old, new) in [
        ("4F485E", "E5E4E2"),
        ("2B1A54", "000000"),
        ("5C2D91", "66023C"),
        ("7A5AB5", "990024"),
    ] {
        assert_eq!(
            tab_colours(&format!(r#"<sheetPr><tabColor rgb="FF{old}"/></sheetPr>"#)),
            (
                format!(r#"<sheetPr><tabColor rgb="FF{new}"/></sheetPr>"#),
                1
            )
        );
    }
}

#[test]
fn theme_slots_keep_the_system_window_colours() {
    let theme = concat!(
        r#"<a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1>"#,
        r#"<a:accent1><a:srgbClr val="5C2D91"/></a:accent1>"#,
        r#"<a:hlink><a:srgbClr val="0563C1"/></a:hlink>"#,
    );
    assert_eq!(
        theme_slots(theme),
        concat!(
            r#"<a:dk1><a:sysClr val="windowText" lastClr="000000"/></a:dk1>"#,
            r#"<a:accent1><a:srgbClr val="66023C"/></a:accent1>"#,
            r#"<a:hlink><a:srgbClr val="66023C"/></a:hlink>"#,
        )
    );
}

#[test]
fn white_text_becomes_platinum_but_white_borders_stay() {
    let styles = concat!(
        r#"<font><color rgb="FFFFFFFF"/></font>"#,
        r#"<border><top><color rgb="FFFFFFFF"/></top></border>"#,
    );
    assert_eq!(
        platinum_text(styles),
        (
            concat!(
                r#"<font><color rgb="FFE5E4E2"/></font>"#,
                r#"<border><top><color rgb="FFFFFFFF"/></top></border>"#,
            )
            .into(),
            1
        )
    );
}

#[test]
fn passed_checks_get_their_own_green_font_and_links_keep_theirs() {
    let styles = concat!(
        r#"<styleSheet><fonts count="1"><font><color rgb="FF008000"/></font></fonts>"#,
        r#"<fills count="2"><fill><patternFill patternType="none"/></fill>"#,
        r#"<fill><patternFill patternType="solid"><fgColor rgb="FFDBE4E0"/></patternFill></fill></fills>"#,
        r#"<cellXfs count="2"><xf fontId="0" fillId="0"/><xf fontId="0" fillId="1"/></cellXfs>"#,
        r#"<dxfs count="2"><dxf><font><color rgb="FF008000"/></font>"#,
        r#"<fill><patternFill><bgColor rgb="FFDBE4E0"/></patternFill></fill></dxf>"#,
        r#"<dxf><font><color rgb="FF008000"/></font></dxf></dxfs></styleSheet>"#,
    );
    let (result, count) = passed_green(styles).unwrap();
    assert_eq!(count, 2);
    assert!(result.contains(concat!(
        r#"<fonts count="2"><font><color rgb="FF008000"/></font>"#,
        r#"<font><color rgb="FF0F4B32"/></font></fonts>"#,
    )));
    assert!(result.contains(r#"<xf fontId="0" fillId="0"/><xf fontId="1" fillId="1"/>"#));
    assert!(result.contains(r#"<dxf><font><color rgb="FF008000"/></font></dxf>"#));
    assert_eq!(passed_green(&result).unwrap(), (result, 0));
}

#[test]
fn passed_checks_sharing_a_font_share_one_copy() {
    let styles = concat!(
        r#"<styleSheet><fonts count="2"><font><color rgb="FF008000"/></font><font><b/></font></fonts>"#,
        r#"<fills count="1"><fill><patternFill patternType="solid"><fgColor rgb="FFDBE4E0"/></patternFill></fill></fills>"#,
        r#"<cellXfs count="4"><xf fontId="0" fillId="0"/><xf fontId="0" fillId="0"/>"#,
        r#"<xf fontId="1" fillId="0"/><xf numFmtId="0"/></cellXfs></styleSheet>"#,
    );
    let (result, count) = passed_green(styles).unwrap();
    assert_eq!(count, 2);
    assert!(result.contains(r#"<font><b/></font><font><color rgb="FF0F4B32"/></font></fonts>"#));
    assert!(result.contains(concat!(
        r#"<xf fontId="2" fillId="0"/><xf fontId="2" fillId="0"/>"#,
        r#"<xf fontId="1" fillId="0"/><xf numFmtId="0"/>"#,
    )));
}

#[test]
fn passed_green_reads_only_plain_font_indices_inside_the_fonts() {
    let styles = |xf: &str| {
        format!(
            r#"<styleSheet><fonts count="1"><font><color rgb="FF008000"/></font></fonts><fills count="1"><fill><patternFill patternType="solid"><fgColor rgb="FFDBE4E0"/></patternFill></fill></fills><cellXfs count="1">{xf}</cellXfs></styleSheet>"#
        )
    };
    // Python's \d and int() read the Arabic-Indic digit zero as font 0.
    let unicode = styles("<xf fontId=\"\u{660}\" fillId=\"0\"/>");
    assert_eq!(passed_green(&unicode).unwrap(), (unicode.clone(), 0));
    assert_eq!(
        passed_green(&styles(r#"<xf fontId="1" fillId="0"/>"#)).unwrap_err(),
        "a cell format points at font 1, beyond the 1 stored"
    );
}

#[test]
fn passed_green_leaves_styles_without_cell_formats() {
    let styles = "<styleSheet><fonts/></styleSheet>";
    assert_eq!(passed_green(styles).unwrap(), (styles.into(), 0));
}

#[test]
fn hue_map_leaves_greys_alone() {
    assert_eq!(hue_map("808080"), None);
}

#[test]
fn recolour_refuses_a_colour_still_remappable_after_one_pass() {
    assert_eq!(
        recolour(r#"<color rgb="FFE07040"/>"#).unwrap_err(),
        "remap is not a fixed point: A28F7E is still remappable after one pass"
    );
}

#[test]
fn hls_to_rgb_matches_colorsys_for_a_grey() {
    // colorsys.hls_to_rgb(0.5, 0.4, 0.0) == (0.4, 0.4, 0.4)
    assert_eq!(hls_to_rgb(0.5, 0.4, 0.0), (0.4, 0.4, 0.4));
}

#[test]
fn section_and_rebuilt_follow_python_slicing_and_errors() {
    assert_eq!(
        section("</fonts>a<fonts/>", "fonts").unwrap(),
        ("</fonts>a".into(), String::new(), "a<fonts/>".into())
    );
    assert_eq!(
        rebuilt("<fill/>", "fonts", &[]).unwrap_err(),
        "fonts element has no opening tag"
    );
}

#[test]
fn ivory_inputs_leave_formats_without_ids_or_with_unknown_ids() {
    let styles = ivory_styles("").replace(
        r#"<xf fontId="2" fillId="0"/>"#,
        r#"<xf numFmtId="0"/><xf fontId="9" fillId="1"/><xf fontId="1" fillId="9"/>"#,
    );
    let (result, count) = ivory_inputs(&styles, "rgb=\"FFE5E4E2\"").unwrap();
    assert_eq!(count, 1);
    assert!(
        result.contains(
            r#"<xf numFmtId="0"/><xf fontId="9" fillId="1"/><xf fontId="1" fillId="9"/>"#
        )
    );
}

#[test]
fn text_colours_report_each_kind_of_change() {
    let run = |styles: &str| {
        let mut parts = Parts::new();
        parts.insert("xl/styles.xml".into(), styles.as_bytes().to_vec());
        let mut changes = Vec::new();
        let result = text_colours(&mut parts, &mut changes).unwrap();
        assert_eq!(parts["xl/styles.xml"], result.as_bytes());
        changes
    };
    assert_eq!(
        run(&ivory_styles("")),
        [
            "ivory text made platinum (2 entries)",
            "ivory input fills made platinum (1 entries)",
            "ivory fills made white (2 entries)",
        ]
    );
    let passed = concat!(
        r#"<styleSheet><fonts count="1"><font><color rgb="FF008000"/></font></fonts>"#,
        r#"<fills count="1"><fill><patternFill patternType="solid"><fgColor rgb="FFDBE4E0"/></patternFill></fill></fills>"#,
        r#"<cellXfs count="1"><xf fontId="0" fillId="0"/></cellXfs></styleSheet>"#,
    );
    assert_eq!(run(passed), ["passed checks made green (1 entries)"]);
}
