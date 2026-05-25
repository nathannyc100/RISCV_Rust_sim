//use std::fs;
use std::io;

mod alu;
mod cpu;
mod decode;
mod isa;
mod ram;
mod regs;

fn main() {
    println!("Hello, world!");

    let mut input = String::new();

    let mut cpu: cpu::Cpu = cpu::Cpu::new();

    loop {
        io::stdin().read_line(&mut input).unwrap();

        let trimmed_input = input.trim().to_string();

        if (trimmed_input == "quit") {
            return;
        }

        if (trimmed_input == "loadRam") {
            println!("loading ram");
            cpu.load_ram("../main.hex");
        }

        if (trimmed_input == "s") {
            cpu.step();
        }

        input.clear();
    }
}
