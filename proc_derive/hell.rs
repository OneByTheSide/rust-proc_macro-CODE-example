extern crate lib;
use lib::HellMacro;

trait HellMacro
{
	fn welcome();
}

#[derive(HellMacro)]
struct A;

fn main()
{
	A::welcome();
}
