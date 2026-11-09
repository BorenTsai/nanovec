0000000100005ccc <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E>:
100005ccc:     	sub	sp, sp, #0x50
100005cd0:     	stp	x29, x30, [sp, #0x40]
100005cd4:     	add	x29, sp, #0x40
100005cd8:     	stp	x1, x3, [sp]
100005cdc:     	cmp	x1, x3
100005ce0:     	b.ne	0x100005d10 <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E+0x44>
100005ce4:     	movi	d0, #0000000000000000
100005ce8:     	cbz	x1, 0x100005d04 <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E+0x38>
100005cec:     	ldr	s1, [x0], #0x4
100005cf0:     	ldr	s2, [x2], #0x4
100005cf4:     	fsub	s1, s1, s2
100005cf8:     	fmadd	s0, s1, s1, s0
100005cfc:     	subs	x1, x1, #0x1
100005d00:     	b.ne	0x100005cec <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E+0x20>
100005d04:     	ldp	x29, x30, [sp, #0x40]
100005d08:     	add	sp, sp, #0x50
100005d0c:     	ret
100005d10:     	str	xzr, [sp, #0x10]
100005d14:     	adrp	x4, 0x100050000 <dyld_stub_binder+0x100050000>
100005d18:     	add	x4, x4, #0x458
100005d1c:     	mov	x1, sp
100005d20:     	add	x2, sp, #0x8
100005d24:     	add	x3, sp, #0x10
100005d28:     	mov	w0, #0x0                ; =0
100005d2c:     	bl	0x100040240 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

