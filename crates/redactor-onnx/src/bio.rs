use redactor_core::{EntityMatch, EntityType, RecognitionSource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BioToken {
    pub text: String,
    pub start: usize,
    pub end: usize,
}

pub fn bio_decode(tokens: &[BioToken], labels: &[String]) -> Vec<EntityMatch> {
    let mut out = Vec::new();
    let mut current_type: Option<(EntityType, usize, usize)> = None;
    for (index, (_token, label)) in tokens.iter().zip(labels).enumerate() {
        let (prefix, entity_type) = split_label(label);
        match prefix {
            "B" | "S" => {
                flush_current(&mut current_type, tokens, &mut out);
                current_type = Some((entity_type, index, index + 1));
            }
            "I" | "E" => {
                if let Some((current, _start, end)) = current_type.as_mut() {
                    if *current == entity_type {
                        *end = index + 1;
                    } else {
                        flush_current(&mut current_type, tokens, &mut out);
                        current_type = Some((entity_type, index, index + 1));
                    }
                } else {
                    current_type = Some((entity_type, index, index + 1));
                }
            }
            _ => flush_current(&mut current_type, tokens, &mut out),
        }
    }
    flush_current(&mut current_type, tokens, &mut out);
    out
}

fn flush_current(
    current: &mut Option<(EntityType, usize, usize)>,
    tokens: &[BioToken],
    out: &mut Vec<EntityMatch>,
) {
    if let Some((entity_type, start, end)) = current.take() {
        if start < end {
            let byte_start = tokens[start].start;
            let byte_end = tokens[end - 1].end;
            let text = tokens[start..end]
                .iter()
                .map(|token| token.text.as_str())
                .collect::<String>();
            out.push(EntityMatch::new(
                byte_start..byte_end,
                text,
                entity_type,
                RecognitionSource::Ner,
                0.75,
            ));
        }
    }
}

fn split_label(label: &str) -> (&str, EntityType) {
    if let Some((prefix, name)) = label.split_once('-') {
        (prefix, entity_type_from_label(name))
    } else if label.eq_ignore_ascii_case("O") {
        ("O", EntityType::Unknown)
    } else {
        ("B", entity_type_from_label(label))
    }
}

fn entity_type_from_label(label: &str) -> EntityType {
    match label.to_ascii_uppercase().as_str() {
        "PER" | "PERSON" => EntityType::Person,
        "LOC" | "LOCATION" | "LOCATION_EXACT" | "ADDRESS" => EntityType::Address,
        "ORG" | "ORGANIZATION" | "ORG_PRIVATE" => EntityType::Organization,
        "COMPANY" => EntityType::Company,
        "CONTACT_PHONE" => EntityType::Phone,
        "CONTACT_EMAIL" => EntityType::Email,
        "CONTACT_HANDLE" => EntityType::Telephone,
        "ID_GOV" => EntityType::IdCard,
        "ID_FINANCIAL" => EntityType::BankCard,
        "DATE_BIRTH" => EntityType::Date,
        _ => EntityType::Unknown,
    }
}
