use riscv::register::sstatus::{self, SPP};

#[repr(C)]
pub struct TrapContext {
    pub x: [usize; 32],
    pub sstatus: usize,
    pub sepc: usize,
}

impl TrapContext {
    pub fn app_init_context(entry: usize, sp: usize) -> Self {
        let mut status = sstatus::read();
        status.set_spp(SPP::User);
        status.set_sie(false);
        status.set_spie(false);

        let mut x = [0; 32];
        x[2] = sp;
        Self { x, sstatus: status.bits(), sepc: entry }
    }
}
