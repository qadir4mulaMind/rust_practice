trait Serialize {
    fn serialize(&self) -> Vec<u8>;
}

trait Deserialize {
    fn deserialize(v: &[u8]) -> Result<Swap, std::fmt::Error>;
}

#[derive(Debug)]
struct Swap {
    qty_1: u32,
    qty_2: u32,
}

impl Serialize for Swap {
    fn serialize(&self) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&self.qty_1.to_be_bytes());
        v.extend_from_slice(&self.qty_2.to_be_bytes());
        v
    }
}

impl Deserialize for Swap {
    fn deserialize(data: &[u8]) -> Result<Self, std::fmt::Error> {
        if data.len() < 8 {
            return Err(std::fmt::Error);
        }
        let qty_1: u32 = u32::from_be_bytes([data[0], data[1], data[2], data[3]]);
        let qty_2: u32 = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
        return Ok(Swap { qty_1, qty_2 });
    }
}

pub fn driver() {
    let s = Swap {
        qty_1: 10,
        qty_2: 20,
    };

    // Struct -> Bytes
    let bytes = s.serialize();
    println!("Serialized bytes: {:?}", bytes);

    // Bytes -> Struct
    let deserialized = Swap::deserialize(&bytes).unwrap();
    println!("Deserialized struct: {:?}", deserialized);
}
