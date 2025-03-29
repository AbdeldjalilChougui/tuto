pub fn concatenate_strings(s: &String, s2:&String) -> String {
    let mut new_str = s.clone();
    new_str.push_str(s2);
    new_str
}