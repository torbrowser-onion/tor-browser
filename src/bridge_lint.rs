pub fn is_supported_transport(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("obfs4 ") || trimmed.starts_with("snowflake ") || trimmed.starts_with("webtunnel ")
}
