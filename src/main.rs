use std::io;
pub struct Rectangle{
    height : i32,
    width : i32,
}

impl Rectangle{
    fn area(&self) -> i32{
        self.height*self.width
    }
}

fn main() {
    loop{
        println!("Enter height");
        let mut height = String::new();
        io::stdin().read_line(&mut height).expect("Invalid Input");
        let height:u32 =  height.trim().parse().expect("Enter a number");

        println!("Enter Width");
        let mut width = String::new();
        io::stdin().read_line(&mut width).expect("Invalid Input");
        let width:u32 =  width.trim().parse().expect("Enter a number");

        let rect1 = Rectangle{
            height : height as i32,
            width : width as i32,
        };
        println!("Area of rectangle is {}",rect1.area());
    }
}
