use std::io;
mod log;
mod store;
use store::Store;

fn main() {
    let mut data = Store::new();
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
                        data.put(k.as_bytes().to_vec(), v.as_bytes().to_vec());
                    }
                    _ => println!("usage ..."),
                }
            },
            Some("delete") => {
                let key = parts.next();
                match key{
                    Some(k) =>{
                        let deleted = data.delete(k.as_bytes());
                        match deleted{
                            Some(d) => {
                                println!("Deleted: {}", String::from_utf8_lossy(&d));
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
                        match data.get(k.as_bytes()){
                            Some(v) => println!("{}", String::from_utf8_lossy(v)),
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
