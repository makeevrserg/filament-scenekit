pub(crate) fn build_lighting_lines(is_lit: bool, bump_expr: Option<&str>) -> Vec<String> {
    if !is_lit {
        return Vec::new();
    }
    let normal = match bump_expr {
        Some(bump_expr) => format!(
            "\tNORMAL = sk_bump(sk_bump_luma({bump_expr}.rgb) * u_bump_height, VERTEX, sk_n);"
        ),
        None => "\tNORMAL = sk_n;".to_owned(),
    };
    vec![
        "\tfloat sk_n_len = length(v_view_normal);".to_owned(),
        "\tvec3 sk_n = (sk_n_len > 1e-6) ? (v_view_normal / sk_n_len) : NORMAL;".to_owned(),
        "\tif (dot(sk_n, VIEW) < 0.0) { sk_n = -sk_n; }".to_owned(),
        normal,
    ]
}
