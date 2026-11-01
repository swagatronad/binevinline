use core::arch::asm;

// Номера сисколлов (SSN) для Windows 10/11 x64
pub const SYS_NT_PROTECT_VIRTUAL_MEMORY: u32 = 0x50;
pub const SYS_NT_ALLOCATE_VIRTUAL_MEMORY: u32 = 0x18;
pub const SYS_NT_CREATE_THREAD_EX: u32 = 0xC1;

pub unsafe fn direct_syscall(ssn: u32, arg1: usize, arg2: usize, arg3: usize, arg4: usize, arg5: usize, arg6: usize) -> i32 {
    let mut status: i32;
    asm!(
        "mov r10, rcx",
        "mov eax, {ssn}",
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
