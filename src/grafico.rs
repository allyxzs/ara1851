use crate::nucleo::Result;
pub fn chart_svg(res: &Result) -> String {
    let mx = res
        .rows
        .iter()
        .map(|r| r.value.abs())
        .fold(1.0_f64, f64::max);
    let h = 100 + res.rows.len() * 52;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"920\" height=\"{h}\" viewBox=\"0 0 920 {h}\">");
    out += &format!("<rect width=\"920\" height=\"{h}\" fill=\"#0a1420\"/>");
    out += "<text x=\"24\" y=\"40\" fill=\"#ffffff\" font-family=\"sans-serif\" font-size=\"21\" font-weight=\"bold\">ARA 1851 — Minutes per segment</text>";
    for (i, r) in res.rows.iter().enumerate() {
        let y = 70 + i * 52;
        let bw = (560.0 * r.value.abs() / mx) as i64;
        out += &format!("<text x=\"24\" y=\"{}\" fill=\"#dbeafe\" font-family=\"sans-serif\" font-size=\"15\">{}</text>", y + 20, r.label);
        out += &format!(
            "<rect x=\"250\" y=\"{y}\" width=\"{bw}\" height=\"30\" rx=\"9\" fill=\"#4ade80\"/>"
        );
        out += &format!("<text x=\"{}\" y=\"{}\" fill=\"#e8f1f8\" font-family=\"sans-serif\" font-size=\"15\">{}</text>", 262 + bw, y + 21, r.value);
    }
    out + "</svg>\n"
}
