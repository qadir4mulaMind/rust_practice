fn fibonacci(n: u32) -> u64{
  if n == 0{
    return 0;
  }

  let mut prev = 0;
  let mut curr = 1;

  for _ in 1..n{
    let next = prev + curr;
    prev = curr;
    curr = next;
  }
  curr
}

pub fn run(){
  let n = 10;
  println!("The {n}th fibonacci number is: {}", fibonacci(n));
}