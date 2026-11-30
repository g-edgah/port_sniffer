use std::{env, net::IpAddr, error::Error, process};
use clap::Parser;

fn main() {

    //let args: Vec<String> = env::args().collect();

    let arguments = Arguments::parse();
    //::new(args).unwrap_or_else(|e| {
    //     eprintln!("error: {}", e);
    //     process::exit(1);
    // });

    // dbg!(&arguments);

    
}
    
#[derive(Debug, Parser)]
#[command(version = "0.1.0", about = "port sniffer")]
struct Arguments {
    #[arg(skip = env!("CARGO_PKG_NAME").to_string())]
    bin_name: String,

    #[arg(short, long="ip")]
    ipaddr: IpAddr,

    #[arg(short, long)]
    threads: u16,
}

// impl Arguments {
//     fn new(args: Vec<String>) -> Result<Arguments, Box<dyn Error>>{

//         if args.len() < 2 {
//             return Err("all required arguments must be provided".into());
//         }

//         //let bin_name = args[0].clone();
//         let flag= args[1].clone();
//         let ipaddr: IpAddr = args[2].parse().map_err(|_e| format!("invalid ip address: {}", args[2]))?;
//         let threads: u16 = args[3].parse().map_err(|_e| format!("invalid threads: {}", args[3]))?;


//         Ok(Arguments {
//              flag,
//              ipaddr, 
//              threads,
//         })

//     }
// }