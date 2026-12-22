// Telnet protocol bytes
const IAC: u8 = 255;
const DONT: u8 = 254;
const DO: u8 = 253;
const WONT: u8 = 252;
const WILL: u8 = 251;
const SB: u8 = 250;
const SE: u8 = 240;

#[derive(Clone, Copy)]
enum State {
    Data,
    Iac,
    Negotiate(u8),
    Sub,
    SubIac,
}

pub struct TelnetClient {
    state: State,
}

impl TelnetClient {
    pub fn new() -> Self {
        Self { state: State::Data }
    }

    pub fn feed(&mut self, input: &[u8], text: &mut Vec<u8>, replies: &mut Vec<u8>) {
        for &b in input {
            self.state = match self.state {
                State::Data if b == IAC => State::Iac,
                State::Data => {
                    text.push(b);
                    State::Data
                }
                State::Iac => match b {
                    IAC => {
                        text.push(b);
                        State::Data
                    }
                    DO | DONT | WILL | WONT => State::Negotiate(b),
                    SB => State::Sub,
                    _ => State::Data,
                },
                State::Negotiate(cmd) => {
                    match cmd {
                        DO => replies.extend([IAC, WONT, b]),   // please enable x
                        WILL => replies.extend([IAC, DONT, b]), // I will enable x
                        _ => {}
                    }
                    State::Data
                }
                State::Sub if b == IAC => State::SubIac,
                State::Sub => State::Sub,
                State::SubIac if b == SE => State::Data,
                State::SubIac => State::Sub,
            }
        }
    }
}
