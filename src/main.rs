use std::env;
use std::io::{self, Write};
use std::net::{IpAddr, TcpStream};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use clap::Parser;

const MAX_PORT: u16 = 65535;

fn main() {

    //let args: Vec<String> = env::args().collect();

    let arguments = Arguments::parse();
    //::new(args).unwrap_or_else(|e| {
    //     eprintln!("error: {}", e);
    //     process::exit(1);
    // });

    // dbg!(&arguments);
    println!("\n");
    println!("starting {}\n", arguments.bin_name);
    println!("ip address: {}", arguments.ipaddr);
    println!("threads: {}", arguments.threads);
    println!("\n");

    let num_threads = arguments.threads;
    let addr = arguments.ipaddr;

    let (tx, rx) = channel();

    for i in 0..num_threads {
        let tx = tx.clone();

        // spawn threads
        thread::spawn(move || {
            scan(tx, i, addr, num_threads);
        });
    }

    let mut out = vec![];

    // kill original sender, tx(the one cloned) to close the channel. the clones are dropped automatically by spawned threads running scan() when they finish executing
    drop(tx);

    // take values out of the channel's buffer one after the other then pushing them into out
    for p in rx {
        out.push(p);
    }

    println!("\n");
    out.sort();
    for v in out {
        println!("{} is open", v);
    }

}
    


fn scan(tx: Sender<u16>, start_port: u16, addr: IpAddr, num_threads: u16) {
    let mut port: u16 = start_port + 1;
    //println!("\n");
    loop {

        // connect to addr addr:port
        match TcpStream::connect((addr, port)) {
            Ok(_) => {
                print!(".");
                //force dots from println above to print immediately
                io::stdout().flush().unwrap();
                tx.send(port).unwrap();
            }
            Err(_) => {}
        }

        // make sure the scanned ports stay within range
        if (MAX_PORT - port) < num_threads {
            break;
        }

        // skip ports handled by other threads
        port += num_threads;
    }

}



#[derive(Debug, Parser)]
#[command(version = "0.1.0", about = "port sniffer")]
struct Arguments {
    #[arg(skip = env!("CARGO_PKG_NAME").to_string())]
    bin_name: String,

    #[arg(short, long="ip")]
    ipaddr: IpAddr,

    #[arg(short, long, default_value_t = 10)]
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