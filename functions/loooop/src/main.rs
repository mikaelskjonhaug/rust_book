fn main() {
    let mut x = 0;
    loop {
        println!("{x}");
        x = x + 1;
        if x == 100000 * 10000 {
            break;
        }
    }
}
