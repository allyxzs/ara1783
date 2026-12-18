use crate::nucleo::{demo, label_en};
pub fn grafico_svg() -> String {
    let r = demo();
    let (w, row_h) = (880, 44);
    let h = 96 + r.bars.len() as i64 * row_h;
    let esc = |x: &str| x.replace('&', "&amp;").replace('<', "&lt;");
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" font-family=\"sans-serif\">", w, h);
    out += &format!("<rect width=\"{}\" height=\"{}\" fill=\"#1a0a12\"/>", w, h);
    out += &format!("<text x=\"36\" y=\"46\" font-size=\"26\" font-weight=\"800\" fill=\"#fdf2f8\">ARA 1783 — Women in Sport Atlas</text>");
    for (i, (k, pct, v)) in r.bars.iter().enumerate() {
        let y = 76 + i as i64 * row_h;
        let bw = ((*pct).clamp(0, 100) as f64) / 100.0 * 480.0;
        let lab = if v.contains('·') { v.clone() } else { format!("{} · {}", label_en(k), v) };
        out += &format!("<text x=\"36\" y=\"{}\" font-size=\"16\" fill=\"#d8a7bf\">{}</text>", y + 20, esc(&lab));
        out += &format!("<rect x=\"36\" y=\"{}\" width=\"480\" height=\"12\" rx=\"6\" fill=\"#ffffff22\"/>", y + 26);
        out += &format!("<rect x=\"36\" y=\"{}\" width=\"{:.1}\" height=\"12\" rx=\"6\" fill=\"#f472b6\"/>", y + 26, bw.max(4.0));
        out += &format!("<text x=\"532\" y=\"{}\" font-size=\"16\" font-weight=\"700\" fill=\"#f472b6\">{}%</text>", y + 38, pct);
    }
    out + "</svg>\n"
}
