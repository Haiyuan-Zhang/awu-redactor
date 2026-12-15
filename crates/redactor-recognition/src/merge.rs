use redactor_core::{EntityMatch, RecognitionSource};

pub fn source_priority(source: RecognitionSource) -> u8 {
    match source {
        RecognitionSource::Dictionary => 0,
        RecognitionSource::Ner => 1,
        RecognitionSource::Regex => 2,
    }
}

pub fn merge_entities(mut candidates: Vec<EntityMatch>) -> Vec<EntityMatch> {
    candidates.sort_by(|left, right| {
        right
            .range
            .len()
            .cmp(&left.range.len())
            .then_with(|| source_priority(left.source).cmp(&source_priority(right.source)))
            .then_with(|| left.range.start.cmp(&right.range.start))
    });
    let mut accepted: Vec<EntityMatch> = Vec::new();
    for candidate in candidates {
        if accepted
            .iter()
            .any(|existing| ranges_overlap(&existing.range, &candidate.range))
        {
            continue;
        }
        accepted.push(candidate);
    }
    accepted.sort_by_key(|entity| entity.range.start);
    accepted
}

fn ranges_overlap(left: &std::ops::Range<usize>, right: &std::ops::Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}
