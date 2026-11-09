0000000100005c6c <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE>:
100005c6c:     	sub	sp, sp, #0x50
100005c70:     	stp	x29, x30, [sp, #0x40]
100005c74:     	add	x29, sp, #0x40
100005c78:     	stp	x1, x3, [sp]
100005c7c:     	cmp	x1, x3
100005c80:     	b.ne	0x100005cac <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE+0x40>
100005c84:     	movi	d0, #0000000000000000
100005c88:     	cbz	x1, 0x100005ca0 <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE+0x34>
100005c8c:     	ldr	s1, [x0], #0x4
100005c90:     	ldr	s2, [x2], #0x4
100005c94:     	fmadd	s0, s1, s2, s0
100005c98:     	subs	x1, x1, #0x1
100005c9c:     	b.ne	0x100005c8c <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE+0x20>
100005ca0:     	ldp	x29, x30, [sp, #0x40]
100005ca4:     	add	sp, sp, #0x50
100005ca8:     	ret
100005cac:     	str	xzr, [sp, #0x10]
100005cb0:     	adrp	x4, 0x100050000 <dyld_stub_binder+0x100050000>
100005cb4:     	add	x4, x4, #0x440
100005cb8:     	mov	x1, sp
100005cbc:     	add	x2, sp, #0x8
100005cc0:     	add	x3, sp, #0x10
100005cc4:     	mov	w0, #0x0                ; =0
100005cc8:     	bl	0x100040240 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

