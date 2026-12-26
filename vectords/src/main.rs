#[derive(Debug)]
enum SpreadSheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    let cells: Vec<SpreadSheetCell> = vec![
        SpreadSheetCell::Int(42),
        SpreadSheetCell::Float(3.14),
        SpreadSheetCell::Text(String::from("Hello")),
    ];

    for cell in &cells {
        match cell {
            SpreadSheetCell::Int(i) => println!("Int: {i}"),
            SpreadSheetCell::Float(f) => println!("Float: {f}"),
            SpreadSheetCell::Text(s) => println!("Text: {s}"),
        }
    }
}
