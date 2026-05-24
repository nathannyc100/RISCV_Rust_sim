use std::fs;

const BLOCKSIZE: usize = 4096;
pub const INSTR_START: u64 = 0x80000000;
const DATA_START: u64 = 0x87c00000;

struct RAMBlock {
    data: [u8; BLOCKSIZE],
    head_addr: u64,
}

impl RAMBlock {
    pub fn new(head_addr: u64) -> Self {
        Self {
            data: [0; BLOCKSIZE],
            head_addr,
        }
    }

    pub fn write(&mut self, addr: u64, data: u8) {
        let offset = (addr - self.head_addr) as usize;

        self.data[offset] = data
    }

    pub fn read(&self, addr: u64) -> u8 {
        let offset = (addr - self.head_addr) as usize;

        return self.data[offset];
    }
}

pub struct RAM {
    blocks: Vec<RAMBlock>,
}

impl RAM {
    pub fn new() -> Self {
        let mut blocks = Vec::new();
        blocks.push(RAMBlock::new(INSTR_START));
        blocks.push(RAMBlock::new(DATA_START));

        Self { blocks }
    }

    pub fn read(&self, address: u64) -> u8 {
        let block = self.get_block(address);

        return block.read(address);
    }

    fn get_block(&self, address: u64) -> &RAMBlock {
        for block in &self.blocks {
            if (address >= block.head_addr && address < block.head_addr + BLOCKSIZE as u64) {
                return &block;
            }
        }

        panic!("Memory out of bounds {}", address);
    }

    pub fn load_ram(&mut self, file_name: &str) {
        let data = fs::read_to_string(file_name).unwrap();

        let bytes: Vec<u8> = data
            .lines() // Splits by \n or \r\n
            .map(|line| line.trim()) // Defensive: removes extra trailing spaces
            .filter(|line| !line.is_empty()) // Skip empty lines
            .map(|line| u32::from_str_radix(line, 16).unwrap())
            .flat_map(|instruction| instruction.to_le_bytes())
            .collect();

        let mut x = INSTR_START;

        for byte in bytes {
            self.blocks[0].write(x, byte);
            x += 1;
        }
    }

    pub fn print_ram(&self) {
        for block in &self.blocks {
            println!("{:x?}", block.data);
        }
    }
}

pub mod memory_manager {
    use crate::ram::RAM;

    pub fn load_instr(ram: &RAM, address: u64) -> u32 {
        let mut instr = [0u8; 4];
        instr[0] = ram.read(address);
        instr[1] = ram.read(address + 1);
        instr[2] = ram.read(address + 2);
        instr[3] = ram.read(address + 3);

        return u32::from_le_bytes(instr);
    }
}
