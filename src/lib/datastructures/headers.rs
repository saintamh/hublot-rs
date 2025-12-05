// file: datastructures/headers.rs

//--------------------------------------------------------------------------------------------------

use std::iter::Map;

//--------------------------------------------------------------------------------------------------

#[derive(Debug, PartialEq)]
pub struct Headers(Vec<(String, String)>);

impl Headers {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn from(pairs: Vec<(&str, &str)>) -> Self {
        let mut headers = Self::new();
        for (k, v) in pairs {
            headers.insert(k, v);
        }
        headers
    }

    pub fn insert(&mut self, key: &str, value: &str) {
        self.0.push((key.to_owned(), value.to_owned()));
    }

    pub fn contains_key(&self, key: &str) -> bool {
        return self.get(key).is_some();
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        // There is no indexing here, no map. This is because we need to support duplicate keys, and
        // we like to retain ordering. We could supplement the Vec with a HashMap, but since we're
        // typically dealing in small numbers of elements here (~10), this feels acceptable.
        let lc_key = key.to_lowercase();
        for (k, v) in &self.0 {
            if k.to_lowercase() == lc_key {
                return Some(v);
            }
        }
        None
    }
}

//--------------------------------------------------------------------------------------------------

fn header_tuple_refs<'a>((k, v): &'a (String, String)) -> (&'a String, &'a String) {
    (k, v)
}

impl<'a> IntoIterator for &'a Headers {
    type Item = (&'a String, &'a String);
    type IntoIter = Map<
        std::slice::Iter<'a, (String, String)>,
        fn(&'a (String, String)) -> (&'a String, &'a String),
    >;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().map(header_tuple_refs)
    }
}

//--------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_creation() {
        let mut headers = Headers::new();
        headers.insert("Key", "Value");
        headers.insert("More", "Data");
        assert_eq!(headers.get("Key"), Some(&"Value".to_owned()));
        assert_eq!(headers.get("Unknown"), None);
    }

    #[test]
    fn into_vec() {
        let mut headers = Headers::new();
        headers.insert("Key", "Value");
        headers.insert("More", "Data");
        let pairs: Vec<(&String, &String)> = headers.into_iter().collect();
        assert_eq!(
            pairs,
            vec![
                // NB ordering is preserved
                (&"Key".to_string(), &"Value".to_string()),
                (&"More".to_string(), &"Data".to_string())
            ]
        );
    }

    #[test]
    fn keys_are_case_insensitive() {
        let mut headers = Headers::new();
        headers.insert("Key", "Value");
        headers.insert("More", "Data");
        assert_eq!(headers.get("Key"), Some(&"Value".to_owned()));
        assert_eq!(headers.get("kEY"), Some(&"Value".to_owned()));
    }

    #[test]
    fn keys_can_be_repeated() {
        let mut headers = Headers::new();
        headers.insert("Key", "One");
        headers.insert("Key", "Two");
        // `get` returns the first value
        assert_eq!(headers.get("Key"), Some(&"One".to_owned()));
        // into_iter returns all the values
        let pairs: Vec<(&String, &String)> = headers.into_iter().collect();
        assert_eq!(
            pairs,
            vec![
                (&"Key".to_string(), &"One".to_string()),
                (&"Key".to_string(), &"Two".to_string())
            ]
        );
    }
}

//--------------------------------------------------------------------------------------------------
