use regex::Regex;

pub fn is_email(email: &str) -> bool {
  let email_regex = Regex::new(r"^[\w\.-]+@[\w\.-]+\.\w+$").unwrap();
  email_regex.is_match(email)
}

pub fn is_password(password: &str) -> bool {
  password.len() >= 8 
}

pub fn is_str_required(str: &str) -> bool {
  !str.trim().is_empty()
}