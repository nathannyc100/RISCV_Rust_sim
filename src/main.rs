//use std::fs;
use std::io;

mod decode;
mod isa;
mod ram;
mod regs;


fn main() {
    println!("Hello, world!");

    let mut ram: ram::RAM = ram::RAM::new();
    let mut regs: regs::Regs = regs::Regs::new();

    let mut input = String::new();

    loop {
        io::stdin().read_line(&mut input).unwrap();

        let trimmed_input = input.trim().to_string();

        if (trimmed_input == "quit") {
            return;
        }

        if (trimmed_input == "loadRam") {
            println!("loading ram");
            ram.load_ram("../main.hex");
            println!("{:x?}", ram::memory_manager::load_instr(&ram, 0x80000000));
        }

        if (trimmed_input == "s") {
            println!("step");
            let pc: u64 = regs.get_pc();
            let instr_hex: u32 = ram::memory_manager::load_instr(&ram, pc);
            let instr: isa::Instr = decode::decode::decode(instr_hex);

            println!("{:?}", instr);

            regs.pc_incr4();
        }

        input.clear();
    }
}
