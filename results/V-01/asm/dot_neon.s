0000000100005e68 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE>:
100005e68:     	sub	sp, sp, #0x50
100005e6c:     	stp	x29, x30, [sp, #0x40]
100005e70:     	add	x29, sp, #0x40
100005e74:     	stp	x1, x3, [sp]
100005e78:     	cmp	x1, x3
100005e7c:     	b.ne	0x100005f88 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x120>
100005e80:     	cmp	x1, #0x10
100005e84:     	b.hs	0x100005ea0 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x38>
100005e88:     	mov	x9, #0x0                ; =0
100005e8c:     	movi.2d	v0, #0000000000000000
100005e90:     	movi.2d	v1, #0000000000000000
100005e94:     	movi.2d	v2, #0000000000000000
100005e98:     	movi.2d	v3, #0000000000000000
100005e9c:     	b	0x100005ef0 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x88>
100005ea0:     	mov	x11, #0x0               ; =0
100005ea4:     	add	x8, x2, #0x20
100005ea8:     	add	x10, x0, #0x20
100005eac:     	movi.2d	v0, #0000000000000000
100005eb0:     	movi.2d	v1, #0000000000000000
100005eb4:     	movi.2d	v2, #0000000000000000
100005eb8:     	movi.2d	v3, #0000000000000000
100005ebc:     	ldp	q4, q5, [x10, #-0x20]
100005ec0:     	ldp	q6, q7, [x8, #-0x20]
100005ec4:     	fmla.4s	v3, v6, v4
100005ec8:     	fmla.4s	v2, v7, v5
100005ecc:     	ldp	q4, q5, [x10], #0x40
100005ed0:     	ldp	q6, q7, [x8], #0x40
100005ed4:     	fmla.4s	v1, v6, v4
100005ed8:     	add	x9, x11, #0x10
100005edc:     	add	x12, x11, #0x20
100005ee0:     	fmla.4s	v0, v7, v5
100005ee4:     	mov	x11, x9
100005ee8:     	cmp	x12, x1
100005eec:     	b.ls	0x100005ebc <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x54>
100005ef0:     	orr	x8, x9, #0x4
100005ef4:     	cmp	x8, x1
100005ef8:     	b.ls	0x100005f04 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x9c>
100005efc:     	mov	x8, x9
100005f00:     	b	0x100005f30 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xc8>
100005f04:     	lsl	x8, x9, #2
100005f08:     	add	x10, x2, x8
100005f0c:     	add	x11, x0, x8
100005f10:     	ldr	q4, [x11], #0x10
100005f14:     	ldr	q5, [x10], #0x10
100005f18:     	fmla.4s	v3, v5, v4
100005f1c:     	add	x8, x9, #0x4
100005f20:     	add	x12, x9, #0x8
100005f24:     	mov	x9, x8
100005f28:     	cmp	x12, x1
100005f2c:     	b.ls	0x100005f10 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xa8>
100005f30:     	cmp	x1, x8
100005f34:     	b.lo	0x100005fa8 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x140>
100005f38:     	movi	d4, #0000000000000000
100005f3c:     	subs	x9, x1, x8
100005f40:     	b.eq	0x100005f64 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xfc>
100005f44:     	lsl	x10, x8, #2
100005f48:     	add	x8, x0, x10
100005f4c:     	add	x10, x2, x10
100005f50:     	ldr	s5, [x8], #0x4
100005f54:     	ldr	s6, [x10], #0x4
100005f58:     	fmadd	s4, s5, s6, s4
100005f5c:     	subs	x9, x9, #0x1
100005f60:     	b.ne	0x100005f50 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xe8>
100005f64:     	fadd.4s	v2, v2, v3
100005f68:     	fadd.4s	v0, v0, v1
100005f6c:     	fadd.4s	v0, v0, v2
100005f70:     	faddp.4s	v0, v0, v0
100005f74:     	faddp.2s	s0, v0
100005f78:     	fadd	s0, s4, s0
100005f7c:     	ldp	x29, x30, [sp, #0x40]
100005f80:     	add	sp, sp, #0x50
100005f84:     	ret
100005f88:     	str	xzr, [sp, #0x10]
100005f8c:     	adrp	x4, 0x100050000 <dyld_stub_binder+0x100050000>
100005f90:     	add	x4, x4, #0x488
100005f94:     	mov	x1, sp
100005f98:     	add	x2, sp, #0x8
100005f9c:     	add	x3, sp, #0x10
100005fa0:     	mov	w0, #0x0                ; =0
100005fa4:     	bl	0x100040240 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
100005fa8:     	adrp	x3, 0x100050000 <dyld_stub_binder+0x100050000>
100005fac:     	add	x3, x3, #0x4a0
100005fb0:     	mov	x0, x8
100005fb4:     	mov	x2, x1
100005fb8:     	bl	0x10003ffc0 <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

