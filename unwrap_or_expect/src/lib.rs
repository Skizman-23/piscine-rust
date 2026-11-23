pub enum Security{
Unknown,
Message,
Warning,
NotFound,
UnexpectedUrl,
}

pub fn fetch_data(server: Result<&str, &str>, security_level: Security) -> String {
   match security_level{
    Security::Unknown=>{
        match server{
        Ok(value)=>value.to_string(),
        Err(err)=>err.unwrap(),
        }
    }

    Security::Message=>{
        match server{
        Ok(value)=>value.to_string(),
        Err(_)=>panic!("ERROR: program stops"),
        }
    }
     Security::Warning=>{
        match server{
        Ok(value)=>value.to_string(),
        Err(_)=>"WARNING: check the server".to_string(),
        }
    }
     Security::NotFound=>{
        match server{
        Ok(value)=>value.to_string(),
        Err(value)=>format!("Not found: {}",value),
        }
    }
    Security::UnexpectedUrl=>{
        match server{
        Ok(value)=>panic!("{}",value),
        Err(value)=>value.to_string(),
        }
    }
   }
}