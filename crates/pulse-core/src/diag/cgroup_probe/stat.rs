/// `comm` sits between the first `(` and the last `)` of a stat line and may contain spaces.
pub(super) fn parse_stat(stat: &str) -> Option<(String, u64)> {
    let (open, close) = (stat.find('(')?, stat.rfind(')')?);
    let mut f = stat.get(close + 1..)?.split_ascii_whitespace().skip(11);
    let ticks = f.next()?.parse::<u64>().ok()? + f.next()?.parse::<u64>().ok()?;
    Some((stat[open + 1..close].to_owned(), ticks))
}
