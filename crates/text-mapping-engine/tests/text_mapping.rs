use std::ops::Range;

use text_mapping_engine::{
    MapError, NodePath, ReplacementPlan, SpanSlice, TextMapFormat, TextOffsetMap, TextReplacement,
    TextSegment, TextSegmentSource,
};

fn segment(
    logical: Range<usize>,
    part: &str,
    path: &str,
    element: &str,
    node: Range<usize>,
) -> TextSegment {
    TextSegment {
        logical_start: logical.start,
        logical_end: logical.end,
        part_name: part.to_string(),
        node_path: path.to_string(),
        stable_id: None,
        element_type: element.to_string(),
        node_text_start: node.start,
        node_text_end: node.end,
    }
}

fn source(
    text: &str,
    part: &str,
    path: &str,
    element: &str,
    node: Range<usize>,
) -> TextSegmentSource {
    TextSegmentSource {
        text: text.to_string(),
        part_name: part.to_string(),
        node_path: path.to_string(),
        stable_id: None,
        element_type: element.to_string(),
        node_text_start: node.start,
        node_text_end: node.end,
    }
}

#[test]
fn from_sources_builds_partitioned_map() {
    let map = TextOffsetMap::from_segment_sources(
        TextMapFormat::Docx,
        vec![
            source("Hello", "word/document.xml", "/body/p[1]/r[1]", "run", 0..5),
            source(
                ", 世界",
                "word/document.xml",
                "/body/p[1]/r[2]",
                "run",
                0..8,
            ),
        ],
    )
    .unwrap();

    assert_eq!(map.full_text, "Hello, 世界");
    assert_eq!(map.meta.total_bytes, map.full_text.len());
    assert_eq!(map.meta.total_spans, 2);
    assert_eq!(map.spans[1].logical_start, 5);
    assert_eq!(map.spans[1].node_text_start, 0);
}

#[test]
fn byte_and_char_offsets_handle_multibyte_text() {
    let map = TextOffsetMap::from_segment_sources(
        TextMapFormat::Docx,
        vec![source(
            "A😀é",
            "word/document.xml",
            "/body/p[1]/r[1]",
            "run",
            0..7,
        )],
    )
    .unwrap();

    assert_eq!(map.byte_to_char_offset(0).unwrap(), 0);
    assert_eq!(map.byte_to_char_offset(1).unwrap(), 1);
    assert_eq!(map.byte_to_char_offset(5).unwrap(), 2);
    assert_eq!(map.byte_to_char_offset(7).unwrap(), 3);
    assert_eq!(map.char_to_byte_offset(0).unwrap(), 0);
    assert_eq!(map.char_to_byte_offset(1).unwrap(), 1);
    assert_eq!(map.char_to_byte_offset(2).unwrap(), 5);
    assert_eq!(map.char_to_byte_offset(3).unwrap(), 7);

    assert_eq!(
        map.byte_to_char_offset(2),
        Err(MapError::OffsetNotOnCharBoundary(2))
    );
    assert_eq!(
        map.byte_to_char_offset(8),
        Err(MapError::ByteOffsetOutOfBounds(8))
    );
    assert_eq!(
        map.char_to_byte_offset(4),
        Err(MapError::CharOffsetOutOfBounds(4))
    );
}

#[test]
fn span_lookup_resolves_boundaries() {
    let map = TextOffsetMap::from_segment_sources(
        TextMapFormat::Pptx,
        vec![
            source(
                "ab",
                "ppt/slides/slide1.xml",
                "/slide[1]/shape[1]/paragraph[1]/run[1]",
                "shape-run",
                0..2,
            ),
            source(
                "cd",
                "ppt/slides/slide1.xml",
                "/slide[1]/shape[1]/paragraph[2]/run[1]",
                "shape-run",
                0..2,
            ),
        ],
    )
    .unwrap();

    assert_eq!(map.span_at_byte_offset(0), Some(0));
    assert_eq!(map.span_at_byte_offset(1), Some(0));
    assert_eq!(map.span_at_byte_offset(2), Some(1));
    assert_eq!(map.span_at_byte_offset(4), None);
}

#[test]
fn range_projection_returns_logical_and_node_ranges() {
    let map = TextOffsetMap::from_segment_sources(
        TextMapFormat::Docx,
        vec![
            source("Hello", "word/document.xml", "/body/p[1]/r[1]", "run", 0..5),
            source(
                ", world",
                "word/document.xml",
                "/body/p[1]/r[2]",
                "run",
                0..7,
            ),
        ],
    )
    .unwrap();

    assert_eq!(
        map.slices_for_byte_range(3..8).unwrap(),
        vec![
            SpanSlice {
                span_index: 0,
                logical_range: 3..5,
                node_text_range: 3..5,
            },
            SpanSlice {
                span_index: 1,
                logical_range: 5..8,
                node_text_range: 0..3,
            },
        ]
    );
}

#[test]
fn cross_run_replacement_assigns_text_to_first_span_only() {
    let map = TextOffsetMap::from_segment_sources(
        TextMapFormat::Docx,
        vec![
            source("Hello", "word/document.xml", "/body/p[1]/r[1]", "run", 0..5),
            source(
                ", world",
                "word/document.xml",
                "/body/p[1]/r[2]",
                "run",
                0..7,
            ),
        ],
    )
    .unwrap();

    let plans = map
        .plan_replacements(&[TextReplacement {
            range: 3..8,
            entity_type: "person".to_string(),
            replacement: "[MASK]".to_string(),
        }])
        .unwrap();

    assert_eq!(plans.len(), 1);
    let ReplacementPlan {
        source_range,
        entity_type,
        replacement,
        span_replacements,
    } = &plans[0];
    assert_eq!(source_range, &(3..8));
    assert_eq!(entity_type, "person");
    assert_eq!(replacement, "[MASK]");
    assert_eq!(span_replacements.len(), 2);
    assert_eq!(span_replacements[0].node_text_range, 3..5);
    assert_eq!(span_replacements[0].replacement.as_deref(), Some("[MASK]"));
    assert_eq!(span_replacements[1].node_text_range, 0..3);
    assert_eq!(span_replacements[1].replacement, None);
}

#[test]
fn replacement_validation_rejects_empty_unsorted_and_overlapping_ranges() {
    let map = TextOffsetMap::from_segment_sources(
        TextMapFormat::Xlsx,
        vec![source(
            "abcd",
            "xl/sharedStrings.xml",
            "/Sheet1!A1",
            "cell",
            0..4,
        )],
    )
    .unwrap();

    assert_eq!(
        map.plan_replacements(&[TextReplacement {
            range: 1..1,
            entity_type: "phone".to_string(),
            replacement: "*".to_string(),
        }]),
        Err(MapError::EmptyReplacementRange(1))
    );
    assert_eq!(
        map.plan_replacements(&[
            TextReplacement {
                range: 2..4,
                entity_type: "phone".to_string(),
                replacement: "*".to_string(),
            },
            TextReplacement {
                range: 0..1,
                entity_type: "phone".to_string(),
                replacement: "*".to_string(),
            },
        ]),
        Err(MapError::UnsortedReplacements(0))
    );
    assert_eq!(
        map.plan_replacements(&[
            TextReplacement {
                range: 0..3,
                entity_type: "phone".to_string(),
                replacement: "*".to_string(),
            },
            TextReplacement {
                range: 2..4,
                entity_type: "phone".to_string(),
                replacement: "*".to_string(),
            },
        ]),
        Err(MapError::OverlappingReplacements(2))
    );
}

#[test]
fn map_validation_rejects_gaps_and_bad_node_ranges() {
    let full_text = "abcd".to_string();
    let gap = vec![
        segment(0..2, "xl/sharedStrings.xml", "/Sheet1!A1", "cell", 0..2),
        segment(3..4, "xl/sharedStrings.xml", "/Sheet1!B1", "cell", 0..1),
    ];
    assert_eq!(
        TextOffsetMap::try_new(TextMapFormat::Xlsx, full_text.clone(), gap),
        Err(MapError::BrokenPartition(3))
    );

    let bad_node = vec![segment(
        0..4,
        "xl/sharedStrings.xml",
        "/Sheet1!A1",
        "cell",
        0..3,
    )];
    assert_eq!(
        TextOffsetMap::try_new(TextMapFormat::Xlsx, full_text, bad_node),
        Err(MapError::SpanTextMismatch(0))
    );
}

#[test]
fn source_text_length_must_match_node_range() {
    assert_eq!(
        TextOffsetMap::from_segment_sources(
            TextMapFormat::Docx,
            vec![source(
                "abc",
                "word/document.xml",
                "/body/p[1]/r[1]",
                "run",
                0..4
            )],
        ),
        Err(MapError::SpanTextMismatch(0))
    );
}

#[test]
fn node_paths_parse_and_render_one_based_indexes() {
    let path = NodePath::parse("/body/p[3]/r[1]").unwrap();
    assert_eq!(path.index_at(1), Some(3));
    assert_eq!(path.index_at(2), Some(1));
    assert_eq!(path.to_path_string(), "/body/p[3]/r[1]");

    let sheet = NodePath::parse("/Sheet1!A1").unwrap();
    assert_eq!(sheet.index_at(0), None);

    assert!(NodePath::parse("/body/p[0]").is_err());
    assert!(NodePath::parse("/body//p[1]").is_err());
    assert!(NodePath::parse("/body/p[x]").is_err());
}
