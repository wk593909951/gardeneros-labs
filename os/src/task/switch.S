.altmacro

.macro SAVE_SN n
    sd s\n, (\n+1)*8(sp)
.endm

.macro LOAD_SN n
    ld s\n, (\n+1)*8(sp)
.endm

    .section .text
    .p2align 2
    .globl __switch
__switch:
    # 13 register slots plus padding to keep the stack 16-byte aligned.
    addi sp, sp, -112
    sd sp, 0(a0)
    sd ra, 0(sp)
    .set n, 0
    .rept 12
        SAVE_SN %n
        .set n, n+1
    .endr

    ld sp, 0(a1)
    ld ra, 0(sp)
    .set n, 0
    .rept 12
        LOAD_SN %n
        .set n, n+1
    .endr
    addi sp, sp, 112
    ret

    .globl __restore_task
__restore_task:
    # Bridge to the batch-era Trap restore until its entry is updated.
    mv a0, sp
    j __restore
