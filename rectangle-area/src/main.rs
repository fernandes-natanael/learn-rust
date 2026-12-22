#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        // fn area(self: &self) -> u32 {
        self.width * self.height
    }
    fn perimeter(&self) -> u32 {
        (self.width * 2) + (self.height * 2)
    }

    // fn funFunc(&self) {
    //     self.area(); //can be possible too
    // }
}
fn main() {
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    println!(
        "{:?}: area({}) perimeter({})",
        rect,
        rect.area(),
        rect.perimeter()
    ); // println!("{rect:?}: {a}");
}
