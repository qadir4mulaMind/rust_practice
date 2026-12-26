#[derive(Debug)]

enum messege{
    Quit,
    Move{x: i32, y: i32},
    Write(String),
    ChangeColor(i32, i32, i32)
}

struct QuitMessege;

struct MoveMessege{
    x: i32, 
    y: i32
}

struct WriteMessege(String);

struct ChangeColorMessege(i32, i32, i32);

fn main(){

}