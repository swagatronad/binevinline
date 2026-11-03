use core::arch::asm;

pub const SYS_NT_PROTECT_VIRTUAL_MEMORY: u32 = 0x50;

pub unsafe fn direct_syscall(ssn: u32, arg1: usize, arg2: usize, arg3: usize, arg4: usize, arg5: usize, arg6: usize) -> i32 {
    let mut status: i32;
    asm!(
        "mov r10, rcx",
        "mov eax, {ssn:e}",
        "syscall",
        "ret",
        ssn = in(reg) ssn,
        in("rcx") arg1,
        in("rdx") arg2,
        in("r8") arg3,
        in("r9") arg4,
        in("r10") arg5,
        in("r11") arg6,
        out("eax") status,
    );
    status
}