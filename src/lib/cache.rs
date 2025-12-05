// file: cache.rs

//--------------------------------------------------------------------------------------------------

use std::error::Error;
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::str;
use std::sync::LazyLock;
use std::time::{Duration, SystemTime};

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use hex;
use regex::Regex;
use sha2::{Digest, Sha256};

use crate::config::ClientConfig;
use crate::datastructures::headers::Headers;
use crate::datastructures::request::Request;
use crate::datastructures::response::Response;

//--------------------------------------------------------------------------------------------------

pub struct Cache {
    root: PathBuf,
    max_age: Duration,
}

impl Cache {
    pub fn new(config: &ClientConfig) -> Self {
        Cache {
            root: Path::new(&config.cache_root).to_path_buf(),
            max_age: config.max_cache_age,
        }
    }

    pub fn get(&self, cache_file: &PathBuf) -> Option<Response> {
        if let Ok(metadata) = fs::metadata(cache_file) {
            if let Ok(mtime) = metadata.modified() {
                if mtime + self.max_age > SystemTime::now() {
                    // cache is fresh
                    return match self.read_cache_file(cache_file) {
                        Ok(response) => Some(response),
                        Err(error) => {
                            eprintln!("Couldn't read {:?} ({}), will re-fetch", cache_file, error);
                            None
                        }
                    };
                }
            }
        }
        None
    }

    fn read_cache_file(&self, cache_file: &PathBuf) -> Result<Response, Box<dyn Error>> {
        let f = fs::File::open(cache_file)?;
        let mut decoder = GzDecoder::new(f);
        let mut buffer = Vec::new();
        decoder.read_to_end(&mut buffer)?;
        let mut f = BufReader::new(&buffer[..]);
        deserialise(&mut f)
    }

    pub fn put(&self, cache_file: &PathBuf, response: &Response) -> Result<(), Box<dyn Error>> {
        if let Some(parent) = cache_file.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let f = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .open(cache_file)?;
        let mut f = GzEncoder::new(f, Compression::default());
        f.write_all(&serialise(response)?)?;
        Ok(())
    }

    pub fn select_key(request: &Request) -> String {
        let mut data: Vec<u8> = request.url.as_bytes().into();
        if let Some(body) = &request.body {
            data.extend(body);
        }
        let digest = Sha256::digest(data);
        let hex_digest = hex::encode(&digest);
        hex_digest[..16].to_owned()
    }

    pub fn select_file(&self, key: &String) -> PathBuf {
        let mut path = self.root.clone();
        if key.len() > 3 {
            path.push(key[..3].to_owned());
            path.push(key[3..].to_owned());
        } else {
            path.push(key);
        }
        path.set_extension("gz");
        return path;
    }
}

//--------------------------------------------------------------------------------------------------
// Serialise a request/response to bytes

struct Serialiser(Vec<u8>);

impl Serialiser {
    fn new() -> Self {
        Serialiser(Vec::new())
    }

    fn text(&mut self, text: &str) {
        self.0.append(&mut text.as_bytes().to_vec());
    }

    fn bytes(&mut self, bytes: &Vec<u8>) {
        self.0.append(&mut bytes.clone());
    }

    fn eol(&mut self) {
        self.text("\r\n");
    }

    fn finish(self) -> Vec<u8> {
        self.0
    }
}

fn serialise_message(
    s: &mut Serialiser,
    headers: &Headers,
    body: Option<&Vec<u8>>,
) -> Result<(), Box<dyn Error>> {
    for (key, value) in headers {
        s.text(key);
        s.text(": ");
        s.text(value);
        s.eol();
    }
    s.eol();

    if let Some(length) = headers.get("Content-Length") {
        let length: usize = length.parse()?;
        let empty_body = Vec::new();
        let body = body.unwrap_or(&empty_body);
        if length != body.len() {
            return Err(format!(
                "Body has len {} but headers declared {}",
                body.len(),
                length
            )
            .into());
        }
        s.bytes(body);
        s.eol();
    } else {
        if body.is_some() {
            return Err("Can't have a body without a content-length".into());
        }
    }

    s.eol();
    Ok(())
}

pub fn serialise(response: &Response) -> Result<Vec<u8>, Box<dyn Error>> {
    let request = &response.request;
    let mut s = Serialiser::new();

    s.text(&request.method);
    s.text(" ");
    s.text(&request.url);
    s.eol();
    serialise_message(&mut s, &request.headers, request.body.as_ref())
        .map_err(|error| format!("Couldn't serialise request: {}", error))?;

    s.text(&response.status_code.to_string());
    if let Some(http_version) = &response.http_version {
        s.text(" ");
        s.text(http_version);
    }
    s.eol();
    serialise_message(&mut s, &response.headers, Some(&response.body))
        .map_err(|error| format!("Couldn't serialise response: {}", error))?;

    Ok(s.finish())
}

//--------------------------------------------------------------------------------------------------

static RE_REQUEST_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\w+) (.+?)\r?\n").unwrap());

static RE_STATUS_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(\d\d\d) (?:.*? )?(HTTP/\d+(?:\.\d+)?)?\r?\n").unwrap());

static RE_HEADER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([^:]+): (.*?)\r?\n$").unwrap());

fn skip_empty_line<R: Read>(reader: &mut BufReader<R>) -> Result<(), Box<dyn Error>> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    if line != "\n" && line != "\r\n" {
        return Err(format!("Expected an empty line, found {:?}", line).into());
    }
    Ok(())
}

fn deserialise_headers<R: Read>(reader: &mut BufReader<R>) -> Result<Headers, Box<dyn Error>> {
    let mut headers = Headers::new();
    let mut line = String::new();
    loop {
        line.clear();
        reader.read_line(&mut line)?;
        if line == "\n" || line == "\r\n" {
            break;
        }
        let matched = RE_HEADER
            .captures(&line)
            .ok_or(format!("Couldn't parse headers: {:?}", line))?;
        headers.insert(&matched[1], &matched[2]);
    }
    Ok(headers)
}

fn deserialise_body<R: Read>(
    reader: &mut BufReader<R>,
    headers: &Headers,
) -> Result<Option<Vec<u8>>, Box<dyn Error>> {
    let body = if let Some(length) = headers.get("Content-Length") {
        let length: usize = length
            .parse()
            .map_err(|_| format!("Can't parse length: {}", length))?;
        let mut body = vec![0u8; length];
        reader.read_exact(&mut body)?;
        skip_empty_line(reader)?;
        Some(body)
    } else {
        None
    };
    skip_empty_line(reader)?;
    Ok(body)
}

fn deserialise_request<R: Read>(reader: &mut BufReader<R>) -> Result<Request, Box<dyn Error>> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let matched = RE_REQUEST_LINE
        .captures(&line)
        .ok_or(format!("Couldn't parse request line: {}", line))?;
    let method = matched[1].to_owned();
    let url = matched[2].to_owned();
    let headers = deserialise_headers(reader)?;
    let body = deserialise_body(reader, &headers)?;
    Ok(Request {
        method,
        url,
        headers,
        body,
        force_cache_stale: false,
    })
}

fn deserialise_response<R: Read>(
    reader: &mut BufReader<R>,
    request: Request,
) -> Result<Response, Box<dyn Error>> {
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let matched = RE_STATUS_LINE
        .captures(&line)
        .ok_or(format!("Couldn't parse status line: {}", line))?;
    let status_code: u16 = matched[1].parse().unwrap();
    let http_version = Some(matched[2].to_owned());
    let headers = deserialise_headers(reader)?;
    let body = deserialise_body(reader, &headers)?;
    let body = body.ok_or("Responses always have a body in this library")?;
    Ok(Response {
        request,
        status_code,
        http_version,
        headers,
        body,
    })
}

pub fn deserialise<R: Read>(reader: &mut BufReader<R>) -> Result<Response, Box<dyn Error>> {
    let request = deserialise_request(reader)?;
    deserialise_response(reader, request)
}

//--------------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn can_serialise_and_deserialise() {
        let response = Response {
            request: Request {
                method: "DELETE".to_owned(),
                url: "http://hublot.test/test/".to_owned(),
                headers: Headers::from(vec![
                    ("Content-Type", "text/plain; charset=UTF-8"),
                    ("Content-Length", "8"),
                ]),
                body: Some("Тест".as_bytes().to_vec()),
                force_cache_stale: false,
            },
            status_code: 418,
            http_version: Some("HTTP/1.1".to_owned()),
            headers: Headers::from(vec![
                ("Content-Type", "text/plain; charset=UTF-8"),
                ("Content-Length", "4"),
            ]),
            body: vec![0xF0, 0x9F, 0x91, 0x8D],
        };

        let as_bytes = serialise(&response).expect("serialisation failed");
        // println!("{}", str::from_utf8(&as_bytes).unwrap());
        assert_eq!(
            deserialise(&mut BufReader::new(Cursor::new(as_bytes)))
                .expect("deserialisation failed"),
            response,
        );
    }
}

//--------------------------------------------------------------------------------------------------
