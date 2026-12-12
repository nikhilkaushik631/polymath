use serde::{Deserialize, Serialize};
use std::io::{Read, Write};

pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;
pub const MAX_RECEIVE_BYTES: usize = 64 * 1024 * 1024;
pub const MIN_RECEIVE_BYTES: usize = 1024 * 1024;
const MAX_METADATA_BYTES: usize = 256 * 1024;
const REQUEST_MAGIC: &[u8; 8] = b"PMREQ001";
const RESPONSE_MAGIC: &[u8; 8] = b"PMRES001";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ticket {
    pub instance: u64,
    pub revision: u64,
    pub generation: u64,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Failure {
    pub class: String,
    pub message: String,
}
impl Failure {
    pub(crate) fn new(class: &str, message: &str) -> Self {
        Self {
            class: class.into(),
            message: message.into(),
        }
    }
}
pub(crate) fn protocol_error() -> Failure {
    Failure::new(
        "worker-protocol",
        "The request worker returned an invalid or incomplete response.",
    )
}
pub(crate) fn io_error() -> Failure {
    Failure::new("worker-io", "The request worker pipe could not complete.")
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Input {
    pub request: request_core::Request,
    pub receive_budget: usize,
    pub ticket: Ticket,
}
impl Input {
    pub fn validate(&self) -> Result<(), Failure> {
        request_core::validate(&self.request).map_err(|e| Failure::new(&e.class, &e.message))?;
        if !(MIN_RECEIVE_BYTES..=MAX_RECEIVE_BYTES).contains(&self.receive_budget) {
            return Err(Failure::new(
                "receive-limit",
                "Choose a receive limit between 1 and 64 MiB.",
            ));
        }
        Ok(())
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Header {
    pub name: String,
    pub value_base64: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ResponseMetadata {
    pub ticket: Ticket,
    pub status: u16,
    /// Standard status label, not a verbatim server reason phrase.
    pub status_text: String,
    pub headers: Vec<Header>,
    /// Final coded entity bytes after transfer framing, before decompression.
    pub encoded_bytes: u64,
    /// Includes consumed redirect bodies, excludes headers/TLS/chunk framing.
    pub received_bytes_total: u64,
    pub decoded_bytes: u64,
    pub elapsed_ms: u64,
    pub redirects_followed: u8,
    pub content_encoding: String,
    pub notes: Vec<String>,
}
pub struct Response {
    pub metadata: ResponseMetadata,
    /// Complete decoded entity bytes; never a formatted/lossy preview.
    pub body: Vec<u8>,
}
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Terminal {
    Success { metadata: ResponseMetadata },
    Failed { error: Failure },
}

fn read_frame(reader: &mut impl Read, magic: &[u8; 8], limit: usize) -> Result<Vec<u8>, Failure> {
    let mut signature = [0u8; 8];
    reader.read_exact(&mut signature).map_err(|_| io_error())?;
    if &signature != magic {
        return Err(protocol_error());
    }
    let mut size = [0u8; 8];
    reader.read_exact(&mut size).map_err(|_| io_error())?;
    let size = usize::try_from(u64::from_be_bytes(size)).map_err(|_| protocol_error())?;
    if size > limit {
        return Err(protocol_error());
    }
    let mut bytes = vec![0; size];
    reader.read_exact(&mut bytes).map_err(|_| io_error())?;
    Ok(bytes)
}
fn write_frame(
    writer: &mut impl Write,
    magic: &[u8; 8],
    bytes: &[u8],
    limit: usize,
) -> Result<(), Failure> {
    if bytes.len() > limit {
        return Err(protocol_error());
    }
    writer
        .write_all(magic)
        .and_then(|_| writer.write_all(&(bytes.len() as u64).to_be_bytes()))
        .and_then(|_| writer.write_all(bytes))
        .map_err(|_| io_error())
}
fn finish_input(reader: &mut impl Read) -> Result<(), Failure> {
    let mut byte = [0];
    if reader.read(&mut byte).map_err(|_| io_error())? != 0 {
        return Err(protocol_error());
    }
    Ok(())
}
pub(crate) fn encode_request(input: &Input) -> Result<Vec<u8>, Failure> {
    input.validate()?;
    let data = serde_json::to_vec(input).map_err(|_| protocol_error())?;
    if data.len() > MAX_REQUEST_BYTES {
        return Err(Failure::new(
            "request-limit",
            "Encoded request and options exceed 1 MiB.",
        ));
    }
    let mut frame = Vec::with_capacity(data.len() + 16);
    write_frame(&mut frame, REQUEST_MAGIC, &data, MAX_REQUEST_BYTES)?;
    Ok(frame)
}
pub(crate) fn read_request(mut reader: impl Read) -> Result<Input, Failure> {
    let data = read_frame(&mut reader, REQUEST_MAGIC, MAX_REQUEST_BYTES)?;
    finish_input(&mut reader)?;
    let input: Input = serde_json::from_slice(&data).map_err(|_| protocol_error())?;
    input.validate()?;
    Ok(input)
}
fn validate_metadata(metadata: &ResponseMetadata, budget: usize) -> Result<(), Failure> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    if !(100..=599).contains(&metadata.status)
        || metadata.status_text.len() > 128
        || metadata.headers.len() > 128
        || metadata.encoded_bytes > budget as u64
        || metadata.received_bytes_total > budget as u64
        || metadata.encoded_bytes > metadata.received_bytes_total
        || metadata.decoded_bytes > budget as u64
        || metadata.redirects_followed > 10
        || metadata.notes.len() > 16
        || metadata.notes.iter().map(String::len).sum::<usize>() > 4096
        || metadata.content_encoding.len() > 32
    {
        return Err(protocol_error());
    }
    let mut header_bytes = 0usize;
    for header in &metadata.headers {
        if header.name.is_empty()
            || header.name.len() > 65536
            || !header
                .name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&b))
        {
            return Err(protocol_error());
        }
        let value = STANDARD
            .decode(&header.value_base64)
            .map_err(|_| protocol_error())?;
        if STANDARD.encode(&value) != header.value_base64
            || value.iter().any(|b| matches!(b, 0 | b'\r' | b'\n'))
        {
            return Err(protocol_error());
        }
        header_bytes = header_bytes
            .checked_add(header.name.len() + value.len() + 4)
            .ok_or_else(protocol_error)?;
        if header_bytes > 65536 {
            return Err(protocol_error());
        }
    }
    Ok(())
}
pub(crate) fn write_response(
    mut writer: impl Write,
    result: Result<Response, Failure>,
) -> Result<(), Failure> {
    let (terminal, body) = match result {
        Ok(response) => {
            validate_metadata(&response.metadata, MAX_RECEIVE_BYTES)?;
            if response.metadata.decoded_bytes != response.body.len() as u64 {
                return Err(protocol_error());
            }
            (
                Terminal::Success {
                    metadata: response.metadata,
                },
                response.body,
            )
        }
        Err(error) => {
            if error.class.len() > 64 || error.message.len() > 1024 {
                return Err(protocol_error());
            }
            (Terminal::Failed { error }, Vec::new())
        }
    };
    let metadata = serde_json::to_vec(&terminal).map_err(|_| protocol_error())?;
    write_frame(&mut writer, RESPONSE_MAGIC, &metadata, MAX_METADATA_BYTES)?;
    writer
        .write_all(&body)
        .and_then(|_| writer.flush())
        .map_err(|_| io_error())
}
pub(crate) fn read_response(
    mut reader: impl Read,
    budget: usize,
    ticket: Ticket,
) -> Result<Response, Failure> {
    let data = read_frame(&mut reader, RESPONSE_MAGIC, MAX_METADATA_BYTES)?;
    let terminal: Terminal = serde_json::from_slice(&data).map_err(|_| protocol_error())?;
    match terminal {
        Terminal::Failed { error } => {
            if error.class.len() > 64 || error.message.len() > 1024 {
                return Err(protocol_error());
            }
            finish_input(&mut reader)?;
            Err(error)
        }
        Terminal::Success { metadata } => {
            validate_metadata(&metadata, budget)?;
            if metadata.ticket != ticket {
                return Err(protocol_error());
            }
            let mut body =
                vec![0; usize::try_from(metadata.decoded_bytes).map_err(|_| protocol_error())?];
            reader.read_exact(&mut body).map_err(|_| io_error())?;
            finish_input(&mut reader)?;
            Ok(Response { metadata, body })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ticket() -> Ticket {
        Ticket {
            instance: 1,
            revision: 2,
            generation: 3,
        }
    }
    fn response() -> Response {
        Response {
            metadata: ResponseMetadata {
                ticket: ticket(),
                status: 200,
                status_text: "OK".into(),
                headers: Vec::new(),
                encoded_bytes: 3,
                received_bytes_total: 3,
                decoded_bytes: 3,
                elapsed_ms: 1,
                redirects_followed: 0,
                content_encoding: "identity".into(),
                notes: Vec::new(),
            },
            body: vec![0, 0xff, 0x41],
        }
    }
    #[test]
    fn exact_binary_body_survives_protocol_without_text_or_base64_projection() {
        let mut wire = Vec::new();
        write_response(&mut wire, Ok(response())).unwrap();
        let value = read_response(wire.as_slice(), MIN_RECEIVE_BYTES, ticket()).unwrap();
        assert_eq!(value.body, [0, 255, 65]);
        assert_eq!(value.metadata.decoded_bytes, 3);
    }
    #[test]
    fn advertised_oversize_is_rejected_before_body_allocation() {
        let mut wire = RESPONSE_MAGIC.to_vec();
        wire.extend_from_slice(&u64::MAX.to_be_bytes());
        assert_eq!(
            read_response(wire.as_slice(), MIN_RECEIVE_BYTES, ticket())
                .err()
                .unwrap()
                .class,
            "worker-protocol"
        );
    }
    #[test]
    fn truncated_trailing_and_wrong_ticket_responses_are_rejected() {
        let mut wire = Vec::new();
        write_response(&mut wire, Ok(response())).unwrap();
        assert!(read_response(&wire[..wire.len() - 1], MIN_RECEIVE_BYTES, ticket()).is_err());
        let mut wrong = ticket();
        wrong.generation += 1;
        assert!(read_response(wire.as_slice(), MIN_RECEIVE_BYTES, wrong).is_err());
        wire.push(0);
        assert!(read_response(wire.as_slice(), MIN_RECEIVE_BYTES, ticket()).is_err());
    }
    #[test]
    fn request_frame_enforces_whole_encoded_budget_and_closes_input() {
        let mut request = request_core::Request::default();
        request.url = "https://example.test/".into();
        let input = Input {
            request,
            receive_budget: MIN_RECEIVE_BYTES,
            ticket: ticket(),
        };
        let mut encoded = encode_request(&input).unwrap();
        let decoded = read_request(encoded.as_slice()).unwrap();
        assert_eq!(decoded.ticket, ticket());
        encoded.push(0);
        assert!(read_request(encoded.as_slice()).is_err());
    }
    #[test]
    fn response_row_limit_and_incorrect_byte_count_cannot_be_published() {
        let mut value = response();
        value.metadata.headers = vec![
            Header {
                name: "x".into(),
                value_base64: String::new()
            };
            129
        ];
        assert!(write_response(Vec::new(), Ok(value)).is_err());
        let mut value = response();
        value.metadata.decoded_bytes = 2;
        assert!(write_response(Vec::new(), Ok(value)).is_err());
    }
}
