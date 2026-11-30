use std::{env, net::IpAddr, error::Error, process};

fn main() {

    let args: Vec<String> = env::args().collect();

    let arguments = Arguments::new(args).unwrap_or_else(|_e| {
        eprintln!("error: please provide valid arguments");
        process::exit(1);
    });

    dbg!(&arguments);
}
    
#[derive(Debug)]
struct Arguments {
    flag: String,
    ipaddr: IpAddr,
    threads: u16,
}

impl Arguments {
    fn new(args: Vec<String>) -> Result<Arguments, Box<dyn Error>>{

        if args.len() < 2 {
            return Err("all required arguments must be provided".into());
        }

        //let bin_name = args[0].clone();
        let flag= args[1].clone();
        let ipaddr: IpAddr = args[2].parse()?;
        let threads: u16 = args[3].parse()?;


        Ok(Arguments {
             flag,
             ipaddr, 
             threads,
        })

    }
}