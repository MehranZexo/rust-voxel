use std::io;

pub const MAX_DATAGRAM: usize = 1400;

#[derive(Clone, Debug, PartialEq)]
pub enum Message {
    PlayerJoin {
        player_id: u32,
    },
    PlayerLeave {
        player_id: u32,
    },
    TransformUpdate {
        player_id: u32,
        position: [f32; 3],
        yaw: f32,
        pitch: f32,
    },
    BlockEdit {
        player_id: u32,
        position: [i32; 3],
        block: u8,
    },
    EntityState {
        entity_id: u32,
        position: [f32; 3],
        yaw: f32,
        state: u8,
    },
    VoiceFrame {
        player_id: u32,
        sequence: u16,
        payload: Vec<u8>,
    },
    Chat {
        player_id: u32,
        text: String,
    },
    WorldSeed {
        seed: u32,
    },
}

impl Message {
    pub fn encode(&self) -> io::Result<Vec<u8>> {
        let mut out = Vec::with_capacity(128);
        match self {
            Self::PlayerJoin { player_id } => {
                out.push(1);
                put_u32(&mut out, *player_id);
            }
            Self::PlayerLeave { player_id } => {
                out.push(2);
                put_u32(&mut out, *player_id);
            }
            Self::TransformUpdate {
                player_id,
                position,
                yaw,
                pitch,
            } => {
                out.push(3);
                put_u32(&mut out, *player_id);
                for v in position {
                    put_f32(&mut out, *v);
                }
                put_f32(&mut out, *yaw);
                put_f32(&mut out, *pitch);
            }
            Self::BlockEdit {
                player_id,
                position,
                block,
            } => {
                out.push(4);
                put_u32(&mut out, *player_id);
                for v in position {
                    put_i32(&mut out, *v);
                }
                out.push(*block);
            }
            Self::EntityState {
                entity_id,
                position,
                yaw,
                state,
            } => {
                out.push(5);
                put_u32(&mut out, *entity_id);
                for v in position {
                    put_f32(&mut out, *v);
                }
                put_f32(&mut out, *yaw);
                out.push(*state);
            }
            Self::VoiceFrame {
                player_id,
                sequence,
                payload,
            } => {
                if payload.len() + 7 > MAX_DATAGRAM {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "voice frame too large",
                    ));
                }
                out.push(6);
                put_u32(&mut out, *player_id);
                out.extend_from_slice(&sequence.to_le_bytes());
                out.extend_from_slice(&(payload.len() as u16).to_le_bytes());
                out.extend_from_slice(payload);
            }
            Self::Chat { player_id, text } => {
                if text.len() > 1024 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "chat message too long",
                    ));
                }
                out.push(7);
                put_u32(&mut out, *player_id);
                out.extend_from_slice(&(text.len() as u16).to_le_bytes());
                out.extend_from_slice(text.as_bytes());
            }
            Self::WorldSeed { seed } => {
                out.push(8);
                put_u32(&mut out, *seed);
            }
        }
        if out.len() > MAX_DATAGRAM {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "message too large",
            ));
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let mut r = Reader { bytes, at: 0 };
        let tag = r.u8()?;
        let msg = match tag {
            1 => Self::PlayerJoin {
                player_id: r.u32()?,
            },
            2 => Self::PlayerLeave {
                player_id: r.u32()?,
            },
            3 => Self::TransformUpdate {
                player_id: r.u32()?,
                position: [r.f32()?, r.f32()?, r.f32()?],
                yaw: r.f32()?,
                pitch: r.f32()?,
            },
            4 => Self::BlockEdit {
                player_id: r.u32()?,
                position: [r.i32()?, r.i32()?, r.i32()?],
                block: r.u8()?,
            },
            5 => Self::EntityState {
                entity_id: r.u32()?,
                position: [r.f32()?, r.f32()?, r.f32()?],
                yaw: r.f32()?,
                state: r.u8()?,
            },
            6 => {
                let player_id = r.u32()?;
                let sequence = r.u16()?;
                let n = r.u16()? as usize;
                Self::VoiceFrame {
                    player_id,
                    sequence,
                    payload: r.take(n)?.to_vec(),
                }
            }
            7 => {
                let player_id = r.u32()?;
                let n = r.u16()? as usize;
                let text = std::str::from_utf8(r.take(n)?)
                    .map_err(|_| invalid("chat message is not valid UTF-8"))?
                    .to_owned();
                Self::Chat { player_id, text }
            }
            8 => Self::WorldSeed { seed: r.u32()? },
            _ => return Err(invalid("unknown message type")),
        };
        if r.at != bytes.len() {
            return Err(invalid("trailing packet data"));
        }
        Ok(msg)
    }
}

fn put_u32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_i32(out: &mut Vec<u8>, v: i32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn put_f32(out: &mut Vec<u8>, v: f32) {
    out.extend_from_slice(&v.to_le_bytes());
}
fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn take(&mut self, len: usize) -> io::Result<&'a [u8]> {
        let end = self
            .at
            .checked_add(len)
            .filter(|end| *end <= self.bytes.len())
            .ok_or_else(|| invalid("truncated packet"))?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }
    fn u8(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }
    fn u16(&mut self) -> io::Result<u16> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn i32(&mut self) -> io::Result<i32> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn f32(&mut self) -> io::Result<f32> {
        Ok(f32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
}
