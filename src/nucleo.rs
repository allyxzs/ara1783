// ARA 1783 Women in Sport Atlas — core logic (pure, testable).

pub struct Result { pub stats: Vec<(String,String)>, pub bars: Vec<(String,i64,String)>,
    pub items: Vec<(String,String,String)>, pub notes: Vec<String> }
// year, athlete, sport, impact (editorial), note
const M: &[(i64,&str,&str,i64,&str)] = &[
 (1960,"Wilma Rudolph","athletics",9,"first American woman to win 3 golds at one Games (Rome)"),
 (1967,"Kathrine Switzer","marathon",9,"ran Boston Marathon despite attempts to remove her"),
 (1973,"Billie Jean King","tennis",10,"won the Battle of the Sexes; pushed for equal prize money"),
 (1976,"Nadia Comaneci","gymnastics",10,"first perfect 10 in Olympic gymnastics (Montreal)"),
 (1984,"Joan Benoit","marathon",8,"won the first Olympic women's marathon (Los Angeles)"),
 (2012,"Claressa Shields","boxing",8,"Olympic boxing gold at 17 in London, repeated in Rio"),
 (2016,"Simone Biles","gymnastics",10,"four golds in Rio; redefined difficulty in the sport"),
 (2016,"Katie Ledecky","swimming",9,"dominant distance freestyle golds in Rio"),
 (2017,"Serena Williams","tennis",10,"23rd Grand Slam singles title at the Australian Open"),
 (2018,"Marta","football",9,"sixth FIFA Best award; all-time World Cup top scorer (17 goals)"),
 (2021,"Allyson Felix","athletics",9,"11th Olympic medal in Tokyo, most decorated US track athlete"),
 (2024,"Rebeca Andrade","gymnastics",9,"floor gold in Paris, Brazil's most decorated Olympian"),
];
pub fn compute(from: i64, to: i64, sport: &str) -> std::result::Result<Result,String> {
    if from > to { return Err("from must be <= to".into()); }
    if !["all","athletics","marathon","tennis","gymnastics","swimming","boxing","football"].contains(&sport) {
        return Err("invalid sport".into()); }
    let rows: Vec<_> = M.iter().filter(|m| m.0>=from && m.0<=to && (sport=="all" || m.2==sport)).collect();
    let mut sports: Vec<&str> = rows.iter().map(|m| m.2).collect(); sports.sort(); sports.dedup();
    let span = if rows.len()>1 { rows[rows.len()-1].0 - rows[0].0 } else { 0 };
    let avg = if rows.is_empty() { 0.0 } else { rows.iter().map(|m| m.3).sum::<i64>() as f64 / rows.len() as f64 };
    let mut bars = Vec::new();
    for d in (1960..=2020).step_by(10) {
        let c = rows.iter().filter(|m| m.0>=d && m.0<d+10).count() as i64;
        if c>0 { bars.push(("decade".to_string(), c*20, format!("{}s · {}", d, c))); }
    }
    Ok(Result{
        stats: vec![("milestones".into(), rows.len().to_string()),("span".into(), span.to_string()),
                    ("sports".into(), sports.len().to_string()),("impact".into(), format!("{:.1}", avg))],
        bars,
        items: rows.iter().map(|m| (format!("{} {}", m.0, m.1), m.4.to_string(), format!("{} · {}", m.2, m.3))).collect(),
        notes: if rows.is_empty() { vec!["empty".into()] } else { vec!["curated".into()] },
    })
}

pub fn label_en(k: &str) -> &str {
    match k {
        "milestones" => "Milestones",
        "span" => "Span (years)",
        "sports" => "Sports",
        "impact" => "Avg impact (editorial)",
        "decade" => "Milestones by decade",
        "curated" => "Curated selection — impact scores are editorial, for sorting only.",
        "empty" => "No milestones in that range — widen the years or pick all sports.",
        _ => k,
    }
}
pub fn slogan(lang: &str) -> &str {
    match lang {
        "pt" => "Cartões-medalha das mulheres que moveram a linha de largada.",
        "es" => "Tarjetas-medalla de las mujeres que movieron la línea de salida.",
        _ => "Portrait medal cards for the women who moved the start line.",
    }
}
pub fn esc(x: &str) -> String {
    x.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}
impl Result {
    pub fn to_json(&self) -> String {
        let stats: Vec<String> = self.stats.iter().map(|(k,v)| format!("{{\"k\":\"{}\",\"v\":\"{}\"}}", esc(k), esc(v))).collect();
        let bars: Vec<String> = self.bars.iter().map(|(k,p,v)| format!("{{\"k\":\"{}\",\"pct\":{},\"v\":\"{}\"}}", esc(k), p, esc(v))).collect();
        let items: Vec<String> = self.items.iter().map(|(t,sub,tag)| format!("{{\"title\":\"{}\",\"sub\":\"{}\",\"tag\":\"{}\"}}", esc(t), esc(sub), esc(tag))).collect();
        let notes: Vec<String> = self.notes.iter().map(|x| format!("\"{}\"", esc(x))).collect();
        format!("{{\"stats\":[{}],\"bars\":[{}],\"items\":[{}],\"notes\":[{}]}}",
            stats.join(","), bars.join(","), items.join(","), notes.join(","))
    }
    pub fn format(&self, lang: &str) -> String {
        let mut out = format!("ARA 1783 {}\n", slogan(lang));
        for (k,v) in &self.stats { out += &format!("{}: {}\n", label_en(k), v); }
        for (t,sub,tag) in &self.items { out += &format!("- {} ({}) — {}\n", t, tag, sub); }
        for x in &self.notes { out += &format!("* {}\n", label_en(x)); }
        out
    }
}
pub fn extract_num(body: &str, key: &str) -> Option<i64> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)? + pat.len();
    let rest = body[i..].trim_start_matches(|c| c==':' || c==' ' || c=='\t');
    let num: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c=='-').collect();
    num.parse().ok()
}
pub fn extract_str(body: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = body.find(&pat)? + pat.len();
    let rest = body[i..].trim_start_matches(|c| c==':' || c==' ' || c=='\t');
    let rest = rest.strip_prefix('"')?;
    Some(rest.chars().take_while(|c| *c != '"').collect())
}
pub fn parse_and_compute(body: &str) -> std::result::Result<Result,String> {
    let from = extract_num(body, "from").ok_or("missing from")?;
    let to = extract_num(body, "to").ok_or("missing to")?;
    let sport = extract_str(body, "sport").unwrap_or_else(|| "all".into());
    compute(from, to, &sport)
}
pub fn demo() -> Result { compute(1960, 2026, "all").unwrap() }
