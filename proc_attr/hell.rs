extern crate attr;
use attr::replace_func;
#[replace_func]
fn log()
{
	println!("NOTHING HERE");
}
fn main()
{
	log();
}

