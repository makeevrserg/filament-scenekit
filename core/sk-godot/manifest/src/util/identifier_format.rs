pub fn format_id_safe(text: &str) -> String {
    text.chars()
        .map(|character| {
            let is_kept = character.is_ascii_alphanumeric() || character == '_' || character == '-';
            if is_kept { character } else { '_' }
        })
        .collect()
}

pub fn format_snake_path(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for character in path.chars() {
        let lower: String = character.to_lowercase().collect();
        if lower == character.to_string() {
            out.push(character);
        } else {
            out.push('_');
            out.push_str(&lower);
        }
    }
    out
}
