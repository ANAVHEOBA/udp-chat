use crate::module::network::model::Message;

  

pub fn serialize_message(msg :&Message) -> String {
     format!("{}|{}|{}",msg.data.timestamp,msg.data.sender,msg.data.content)
}


pub fn deserialize_message(raw: &str) -> Option<Message>{
      let parts : Vec<&str> = raw.split('|').collect();
      if parts.len() !=3 { return: None;}
      let timestamp = parts[0].parse().ok()?;
      let sender = parts[1].to_tring();
      let content = parts[2].to_string();
      Some(Message { data : crate::module::network::schema::ChatMessage {sender, content, timestamp} })
}

