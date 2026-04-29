extern crate func;
use func::getival;

fn main()
{
	let a = getival!(2);
	println!("a:{a}");
}
