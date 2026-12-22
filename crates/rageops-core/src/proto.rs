use std::collections::HashMap;
use thiserror::Error;

const MAX_FRAME_LEN: usize = 16 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum ProtoError {
    #[error("unexpected end of buffer")]
    UnexpectedEof,
    #[error("varint overflow")]
    VarintOverflow,
    #[error("unsupported wire type {0}")]
    UnsupportedWireType(u8),
}

#[derive(Debug, Default, Clone)]
pub struct MasterServer {
    pub endpoint: String,
    pub data: MasterServerData,
}

#[derive(Debug, Default, Clone)]
pub struct MasterServerData {
    pub sv_maxclients: i32,
    pub clients: i32,
    pub protocol: i32,
    pub hostname: String,
    pub gametype: String,
    pub mapname: String,
    pub resources: Vec<String>,
    pub server: String,
    pub vars: HashMap<String, String>,
    pub enhanced_host_support: bool,
    pub upvote_power: i32,
    pub self_reported_clients: i32,
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    fn read_varint(&mut self) -> Result<u64, ProtoError> {
        let mut result: u64 = 0;
        let mut shift = 0;
        while self.pos < self.buf.len() {
            let byte = self.buf[self.pos];
            self.pos += 1;
            result |= u64::from(byte & 0x7f)
                .checked_shl(shift)
                .ok_or(ProtoError::VarintOverflow)?;
            if byte & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
            if shift >= 64 {
                return Err(ProtoError::VarintOverflow);
            }
        }
        Err(ProtoError::UnexpectedEof)
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], ProtoError> {
        let end = self.pos.checked_add(len).ok_or(ProtoError::UnexpectedEof)?;
        if end > self.buf.len() {
            return Err(ProtoError::UnexpectedEof);
        }
        let slice = &self.buf[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn read_len_delimited(&mut self) -> Result<&'a [u8], ProtoError> {
        let len = self.read_varint()? as usize;
        self.read_bytes(len)
    }

    fn read_string(&mut self) -> Result<String, ProtoError> {
        let bytes = self.read_len_delimited()?;
        Ok(String::from_utf8_lossy(bytes).into_owned())
    }

    fn skip_field(&mut self, wire_type: u8) -> Result<(), ProtoError> {
        match wire_type {
            0 => {
                self.read_varint()?;
                Ok(())
            }
            1 => {
                self.read_bytes(8)?;
                Ok(())
            }
            2 => {
                self.read_len_delimited()?;
                Ok(())
            }
            5 => {
                self.read_bytes(4)?;
                Ok(())
            }
            other => Err(ProtoError::UnsupportedWireType(other)),
        }
    }
}

fn decode_map_entry(bytes: &[u8]) -> Result<(String, String), ProtoError> {
    let mut cur = Cursor::new(bytes);
    let mut key = String::new();
    let mut val = String::new();
    while cur.remaining() > 0 {
        let tag = cur.read_varint()?;
        let field_number = (tag >> 3) as u32;
        let wire_type = (tag & 0x07) as u8;
        match (field_number, wire_type) {
            (1, 2) => key = cur.read_string()?,
            (2, 2) => val = cur.read_string()?,
            _ => cur.skip_field(wire_type)?,
        }
    }
    Ok((key, val))
}

fn decode_server_data(bytes: &[u8]) -> Result<MasterServerData, ProtoError> {
    let mut cur = Cursor::new(bytes);
    let mut data = MasterServerData::default();
    while cur.remaining() > 0 {
        let tag = cur.read_varint()?;
        let field_number = (tag >> 3) as u32;
        let wire_type = (tag & 0x07) as u8;
        match (field_number, wire_type) {
            (1, 0) => data.sv_maxclients = cur.read_varint()? as i32,
            (2, 0) => data.clients = cur.read_varint()? as i32,
            (3, 0) => data.protocol = cur.read_varint()? as i32,
            (4, 2) => data.hostname = cur.read_string()?,
            (5, 2) => data.gametype = cur.read_string()?,
            (6, 2) => data.mapname = cur.read_string()?,
            (8, 2) => data.resources.push(cur.read_string()?),
            (9, 2) => data.server = cur.read_string()?,
            (12, 2) => {
                let entry_bytes = cur.read_len_delimited()?;
                let (k, v) = decode_map_entry(entry_bytes)?;
                data.vars.insert(k, v);
            }
            (16, 0) => data.enhanced_host_support = cur.read_varint()? != 0,
            (17, 0) => data.upvote_power = cur.read_varint()? as i32,
            (20, 0) => data.self_reported_clients = cur.read_varint()? as i32,
            _ => cur.skip_field(wire_type)?,
        }
    }
    Ok(data)
}

pub fn decode_server(bytes: &[u8]) -> Result<MasterServer, ProtoError> {
    let mut cur = Cursor::new(bytes);
    let mut server = MasterServer::default();
    while cur.remaining() > 0 {
        let tag = cur.read_varint()?;
        let field_number = (tag >> 3) as u32;
        let wire_type = (tag & 0x07) as u8;
        match (field_number, wire_type) {
            (1, 2) => server.endpoint = cur.read_string()?,
            (2, 2) => {
                let data_bytes = cur.read_len_delimited()?;
                server.data = decode_server_data(data_bytes)?;
            }
            _ => cur.skip_field(wire_type)?,
        }
    }
    Ok(server)
}

pub struct StreamDecodeResult {
    pub servers: Vec<MasterServer>,
    pub decode_errors: u64,
}

#[derive(Debug, Default)]
pub struct StreamDecoder {
    pending: Vec<u8>,
    decode_errors: u64,
    corrupted: bool,
}

impl StreamDecoder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, chunk: &[u8], mut on_server: impl FnMut(MasterServer)) {
        if self.corrupted {
            return;
        }
        self.pending.extend_from_slice(chunk);

        let mut pos = 0usize;
        while let Some(header) = self.pending[pos..].first_chunk::<4>() {
            let frame_len = u32::from_le_bytes(*header) as usize;
            if frame_len == 0 || frame_len > MAX_FRAME_LEN {
                self.decode_errors += 1;
                self.corrupted = true;
                self.pending = Vec::new();
                return;
            }
            let start = pos + 4;
            let Some(frame) = self.pending.get(start..start + frame_len) else {
                break;
            };
            match decode_server(frame) {
                Ok(srv) => on_server(srv),
                Err(_) => self.decode_errors += 1,
            }
            pos = start + frame_len;
        }
        self.pending.drain(..pos);
    }

    pub fn finish(self) -> u64 {
        self.decode_errors + u64::from(self.pending.len() >= 4)
    }
}

pub fn decode_stream(bytes: &[u8]) -> StreamDecodeResult {
    let mut servers = Vec::new();
    let mut decoder = StreamDecoder::new();
    decoder.push(bytes, |srv| servers.push(srv));
    StreamDecodeResult {
        servers,
        decode_errors: decoder.finish(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_varint(out: &mut Vec<u8>, mut v: u64) {
        loop {
            let mut b = (v & 0x7f) as u8;
            v >>= 7;
            if v != 0 {
                b |= 0x80;
            }
            out.push(b);
            if v == 0 {
                break;
            }
        }
    }

    fn push_bytes(out: &mut Vec<u8>, field: u32, payload: &[u8]) {
        push_varint(out, u64::from((field << 3) | 2));
        push_varint(out, payload.len() as u64);
        out.extend_from_slice(payload);
    }

    fn push_int(out: &mut Vec<u8>, field: u32, val: u64) {
        push_varint(out, u64::from(field << 3));
        push_varint(out, val);
    }

    #[test]
    fn decodes_length_prefixed_server_stream() {
        let mut map_entry = Vec::new();
        push_bytes(&mut map_entry, 1, b"locale");
        push_bytes(&mut map_entry, 2, b"fr-FR");

        let mut data = Vec::new();
        push_int(&mut data, 1, 64);
        push_int(&mut data, 2, 18);
        push_bytes(&mut data, 4, b"Example Hub");
        push_bytes(&mut data, 8, b"example-lobbies");
        push_bytes(&mut data, 9, b"cfx-server b170 linux");
        push_bytes(&mut data, 12, &map_entry);
        push_int(&mut data, 16, 1);

        let mut server = Vec::new();
        push_bytes(&mut server, 1, b"abc123");
        push_bytes(&mut server, 2, &data);

        let mut stream = Vec::new();
        stream.extend_from_slice(&(server.len() as u32).to_le_bytes());
        stream.extend_from_slice(&server);

        let decoded = decode_stream(&stream);
        assert_eq!(decoded.decode_errors, 0);
        assert_eq!(decoded.servers.len(), 1);
        let srv = &decoded.servers[0];
        assert_eq!(srv.endpoint, "abc123");
        assert_eq!(srv.data.sv_maxclients, 64);
        assert_eq!(srv.data.clients, 18);
        assert_eq!(srv.data.hostname, "Example Hub");
        assert_eq!(srv.data.resources, vec!["example-lobbies"]);
        assert_eq!(srv.data.server, "cfx-server b170 linux");
        assert_eq!(
            srv.data.vars.get("locale").map(String::as_str),
            Some("fr-FR")
        );
        assert!(srv.data.enhanced_host_support);
    }

    fn framed_server(endpoint: &[u8]) -> Vec<u8> {
        let mut server = Vec::new();
        push_bytes(&mut server, 1, endpoint);
        let mut frame = (server.len() as u32).to_le_bytes().to_vec();
        frame.extend_from_slice(&server);
        frame
    }

    #[test]
    fn decodes_the_same_servers_whatever_the_chunk_size() {
        let mut stream = framed_server(b"first");
        stream.extend(framed_server(b"second"));
        stream.extend(framed_server(b"third"));

        for size in 1..=stream.len() {
            let mut endpoints = Vec::new();
            let mut decoder = StreamDecoder::new();
            for chunk in stream.chunks(size) {
                decoder.push(chunk, |srv| endpoints.push(srv.endpoint));
            }
            assert_eq!(endpoints, vec!["first", "second", "third"]);
            assert_eq!(decoder.finish(), 0);
        }
    }

    #[test]
    fn counts_truncated_and_corrupted_streams_once() {
        let mut truncated = framed_server(b"first");
        truncated.extend(framed_server(b"second"));
        truncated.pop();
        let decoded = decode_stream(&truncated);
        assert_eq!(decoded.servers.len(), 1);
        assert_eq!(decoded.decode_errors, 1);

        let mut corrupted = framed_server(b"first");
        corrupted.extend_from_slice(&[0; 4]);
        corrupted.extend(framed_server(b"second"));
        let decoded = decode_stream(&corrupted);
        assert_eq!(decoded.servers.len(), 1);
        assert_eq!(decoded.decode_errors, 1);
    }
}
