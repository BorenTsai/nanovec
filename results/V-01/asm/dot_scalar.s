000000010000216c <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE>:
10000216c:     	sub	sp, sp, #0x50
100002170:     	stp	x29, x30, [sp, #0x40]
100002174:     	add	x29, sp, #0x40
100002178:     	stp	x1, x3, [sp]
10000217c:     	cmp	x1, x3
100002180:     	b.ne	0x1000021ac <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE+0x40>
100002184:     	movi	d0, #0000000000000000
100002188:     	cbz	x1, 0x1000021a0 <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE+0x34>
10000218c:     	ldr	s1, [x0], #0x4
100002190:     	ldr	s2, [x2], #0x4
100002194:     	fmadd	s0, s1, s2, s0
100002198:     	subs	x1, x1, #0x1
10000219c:     	b.ne	0x10000218c <__ZN7nanovec7kernels10dot_scalar17h3715e28ba70e747cE+0x20>
1000021a0:     	ldp	x29, x30, [sp, #0x40]
1000021a4:     	add	sp, sp, #0x50
1000021a8:     	ret
1000021ac:     	str	xzr, [sp, #0x10]
1000021b0:     	adrp	x4, 0x10004c000 <dyld_stub_binder+0x10004c000>
1000021b4:     	add	x4, x4, #0x3c0
1000021b8:     	mov	x1, sp
1000021bc:     	add	x2, sp, #0x8
1000021c0:     	add	x3, sp, #0x10
1000021c4:     	mov	w0, #0x0                ; =0
1000021c8:     	bl	0x10003c5bc <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

