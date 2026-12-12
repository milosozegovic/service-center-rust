/// Laravel's `Str::slug`: ASCII, lowercase, words joined by the separator, `@` as "at".
pub fn slug(text: &str, separator: char) -> String {
    let flip = if separator == '-' { '_' } else { '-' };
    let text = deunicode::deunicode_with_tofu(text, "")
        .replace(flip, &separator.to_string())
        .replace('@', &format!("{separator}at{separator}"))
        .to_lowercase();

    let mut slug = String::new();
    let mut gap = false;
    for char in text.chars() {
        if char == separator || char.is_whitespace() {
            gap = true;
        } else if char.is_alphanumeric() {
            if gap && !slug.is_empty() {
                slug.push(separator);
            }
            gap = false;
            slug.push(char);
        }
    }

    slug
}
