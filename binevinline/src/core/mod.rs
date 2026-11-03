pub mod defense;
// BUGFIX #4: `pub mod syscalls;` removed — direct_syscall was broken (args 5/6 lost
//   to r10/r11 clobber), and secure_sleep (only caller) was unused. If you want
//   indirect syscalls back, the asm needs push-to-stack for args >= 5. See notes.