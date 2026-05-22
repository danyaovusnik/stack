use stack::Stack;

fn main() {
    let mut stack = Stack::new();

    stack.push(1);
    stack.push(2);
    stack.push(3);

    println!("len {}", stack.len());
    println!("peek {:?}", stack.peek());
    println!("pop {:?}", stack.pop());
    println!("pop {:?}", stack.pop());
    println!("pop {:?}", stack.pop());
    println!("pop {:?}", stack.pop());
    println!("is_empty {}", stack.is_empty());
}
