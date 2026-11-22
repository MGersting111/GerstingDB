use std::collections::HashMap;
use std::io;

fn main() {
    let mut data = HashMap::new();

    loop {
        let mut buf = String::new();
        io::stdin().read_line(&mut buf).expect("failed to read stdin");



        let mut parts = buf.split_whitespace();
        match parts.next(){
            Some("exit") => {
                break;
            },
            Some("put") => {
                let key = parts.next();
                let value = parts.next();
                match(key, value){
                    (Some(k), Some(v)) => {
                        data.insert(k.to_string(), v.to_string());
                    }
                    _ => println!("usage ..."),
                }
            },
            Some("delete") => {
                let key = parts.next();
                match key{
                    Some(k) =>{
                        let deleted = data.remove(k);
                        match deleted{
                            Some(d) => {
                                println!("Deleted: {d}");
                            },
                            _ => println!("No value found"),
                        }
                    }
                    _ => println!("usage ..."),
                }
            }
            Some("get") => {
                let key = parts.next();
                match key{
                    Some(k) => {
                        match data.get(k){
                            Some(v) => println!("{v}"),
                            None => println!("nothing found"),
                        }
                    }
                    _ => println!("usage ..."),
                }
            }
            Some(other) => println!("unknown: {other}"),
            None => println!("Empty line"),
        }
    }
}
