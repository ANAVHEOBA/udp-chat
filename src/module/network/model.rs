use crate::module::network:schema::ChatMessage;

 pub struct Message {
    pub data : ChatMessage,
 }

 pub struct Peer {
    pub username : String,
    pub ip : String,
    pub port : u16,
}

pub struct ChatSession {
    pub peers: Vec<Peer>,
    pub history: Vec<Message>,
}