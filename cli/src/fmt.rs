/// Format tambala as "MWK X,XXX.XX"
pub fn mwk(tambala: i64) -> String {
    let mwk_whole = tambala / 100;
    let mwk_frac  = (tambala % 100).unsigned_abs();
    // Thousands separator
    let whole_str = mwk_whole.to_string();
    let with_sep = whole_str
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(",");
    format!("MWK {}.{:02}", with_sep, mwk_frac)
}

/// Trim an ISO timestamp to "YYYY-MM-DD HH:MM UTC" for compact display.
pub fn ts(iso: &str) -> &str {
    // "2024-01-15T10:30:00Z" → show up to char 16 ("2024-01-15T10:30")
    let end = iso.find(|c| c == '.' || c == 'Z').unwrap_or(iso.len());
    &iso[..end.min(16)]
}

/// Provider display name.
pub fn provider(p: &str) -> &str {
    match p {
        "airtel" => "Airtel Money",
        "mpamba" => "TNM Mpamba",
        other    => other,
    }
}

/// Status with a short symbol.
pub fn status(s: &str) -> String {
    let sym = match s {
        "success"   => "✓",
        "failed"    => "✗",
        "pending"   => "…",
        "cancelled" => "–",
        _           => "?",
    };
    format!("{sym} {s}")
}
