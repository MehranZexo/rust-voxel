use super::protocol::Message;
use super::MAX_DATAGRAM;
use std::io;
use std::net::{SocketAddr, UdpSocket};

pub trait Transport {
    fn send(&mut self, to: SocketAddr, message: &Message) -> io::Result<()>;
    fn receive(&mut self) -> io::Result<Vec<(SocketAddr, Message)>>;
}

pub struct UdpTransport {
    socket: UdpSocket,
}

impl UdpTransport {
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind(addr)?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket })
    }
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }
}

impl Transport for UdpTransport {
    fn send(&mut self, to: SocketAddr, message: &Message) -> io::Result<()> {
        self.socket.send_to(&message.encode()?, to).map(|_| ())
    }
    fn receive(&mut self) -> io::Result<Vec<(SocketAddr, Message)>> {
        let mut packets = Vec::new();
        let mut buffer = [0u8; MAX_DATAGRAM];
        loop {
            match self.socket.recv_from(&mut buffer) {
                Ok((size, from)) => {
                    if let Ok(message) = Message::decode(&buffer[..size]) {
                        packets.push((from, message));
                    }
                }
                Err(err) if err.kind() == io::ErrorKind::WouldBlock => break,
                Err(err) => return Err(err),
            }
        }
        Ok(packets)
    }
}
