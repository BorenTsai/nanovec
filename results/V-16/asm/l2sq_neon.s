0000000100011f34 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE>:
100011f34:     	sub	sp, sp, #0x50
100011f38:     	stp	x29, x30, [sp, #0x40]
100011f3c:     	add	x29, sp, #0x40
100011f40:     	stp	x1, x3, [sp]
100011f44:     	cmp	x1, x3
100011f48:     	b.ne	0x10001206c <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x138>
100011f4c:     	cmp	x1, #0x10
100011f50:     	b.hs	0x100011f6c <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x38>
100011f54:     	mov	x9, #0x0                ; =0
100011f58:     	movi.2d	v0, #0000000000000000
100011f5c:     	movi.2d	v1, #0000000000000000
100011f60:     	movi.2d	v2, #0000000000000000
100011f64:     	movi.2d	v3, #0000000000000000
100011f68:     	b	0x100011fcc <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x98>
100011f6c:     	mov	x11, #0x0               ; =0
100011f70:     	add	x8, x2, #0x20
100011f74:     	add	x10, x0, #0x20
100011f78:     	movi.2d	v0, #0000000000000000
100011f7c:     	movi.2d	v1, #0000000000000000
100011f80:     	movi.2d	v2, #0000000000000000
100011f84:     	movi.2d	v3, #0000000000000000
100011f88:     	ldp	q4, q5, [x10, #-0x20]
100011f8c:     	ldp	q6, q7, [x8, #-0x20]
100011f90:     	fsub.4s	v4, v4, v6
100011f94:     	fmla.4s	v3, v4, v4
100011f98:     	fsub.4s	v4, v5, v7
100011f9c:     	fmla.4s	v2, v4, v4
100011fa0:     	ldp	q4, q5, [x10], #0x40
100011fa4:     	ldp	q6, q7, [x8], #0x40
100011fa8:     	fsub.4s	v4, v4, v6
100011fac:     	fmla.4s	v1, v4, v4
100011fb0:     	fsub.4s	v4, v5, v7
100011fb4:     	add	x9, x11, #0x10
100011fb8:     	add	x12, x11, #0x20
100011fbc:     	fmla.4s	v0, v4, v4
100011fc0:     	mov	x11, x9
100011fc4:     	cmp	x12, x1
100011fc8:     	b.ls	0x100011f88 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x54>
100011fcc:     	orr	x8, x9, #0x4
100011fd0:     	cmp	x8, x1
100011fd4:     	b.ls	0x100011fe0 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xac>
100011fd8:     	mov	x8, x9
100011fdc:     	b	0x100012010 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xdc>
100011fe0:     	lsl	x8, x9, #2
100011fe4:     	add	x10, x2, x8
100011fe8:     	add	x11, x0, x8
100011fec:     	ldr	q4, [x11], #0x10
100011ff0:     	ldr	q5, [x10], #0x10
100011ff4:     	fsub.4s	v4, v4, v5
100011ff8:     	fmla.4s	v3, v4, v4
100011ffc:     	add	x8, x9, #0x4
100012000:     	add	x12, x9, #0x8
100012004:     	mov	x9, x8
100012008:     	cmp	x12, x1
10001200c:     	b.ls	0x100011fec <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xb8>
100012010:     	cmp	x1, x8
100012014:     	b.lo	0x10001208c <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x158>
100012018:     	movi	d4, #0000000000000000
10001201c:     	subs	x9, x1, x8
100012020:     	b.eq	0x100012048 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x114>
100012024:     	lsl	x10, x8, #2
100012028:     	add	x8, x0, x10
10001202c:     	add	x10, x2, x10
100012030:     	ldr	s5, [x8], #0x4
100012034:     	ldr	s6, [x10], #0x4
100012038:     	fsub	s5, s5, s6
10001203c:     	fmadd	s4, s5, s5, s4
100012040:     	subs	x9, x9, #0x1
100012044:     	b.ne	0x100012030 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xfc>
100012048:     	fadd.4s	v2, v2, v3
10001204c:     	fadd.4s	v0, v0, v1
100012050:     	fadd.4s	v0, v0, v2
100012054:     	faddp.4s	v0, v0, v0
100012058:     	faddp.2s	s0, v0
10001205c:     	fadd	s0, s4, s0
100012060:     	ldp	x29, x30, [sp, #0x40]
100012064:     	add	sp, sp, #0x50
100012068:     	ret
10001206c:     	str	xzr, [sp, #0x10]
100012070:     	adrp	x4, 0x100070000 <dyld_stub_binder+0x100070000>
100012074:     	add	x4, x4, #0xa38
100012078:     	mov	x1, sp
10001207c:     	add	x2, sp, #0x8
100012080:     	add	x3, sp, #0x10
100012084:     	mov	w0, #0x0                ; =0
100012088:     	bl	0x10005b174 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
10001208c:     	adrp	x3, 0x100070000 <dyld_stub_binder+0x100070000>
100012090:     	add	x3, x3, #0xa50
100012094:     	mov	x0, x8
100012098:     	mov	x2, x1
10001209c:     	bl	0x10005aef4 <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

