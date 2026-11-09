0000000100005d30 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E>:
100005d30:     	sub	sp, sp, #0x50
100005d34:     	stp	x29, x30, [sp, #0x40]
100005d38:     	add	x29, sp, #0x40
100005d3c:     	stp	x1, x3, [sp]
100005d40:     	cmp	x1, x3
100005d44:     	b.ne	0x100005e48 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0x118>
100005d48:     	and	x8, x1, #0xf
100005d4c:     	movi	d0, #0000000000000000
100005d50:     	movi	d1, #0000000000000000
100005d54:     	movi	d2, #0000000000000000
100005d58:     	cmp	x1, #0x10
100005d5c:     	b.lo	0x100005e08 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0xd8>
100005d60:     	lsr	x9, x1, #4
100005d64:     	movi.2d	v4, #0000000000000000
100005d68:     	mov	x10, x2
100005d6c:     	mov	x11, x0
100005d70:     	movi.2d	v3, #0000000000000000
100005d74:     	movi.2d	v2, #0000000000000000
100005d78:     	movi.2d	v1, #0000000000000000
100005d7c:     	ldp	q6, q5, [x11, #0x20]
100005d80:     	ldp	q7, q16, [x11], #0x40
100005d84:     	ldp	q18, q17, [x10, #0x20]
100005d88:     	ldp	q19, q20, [x10], #0x40
100005d8c:     	fmla.4s	v3, v20, v16
100005d90:     	fmla.4s	v4, v19, v7
100005d94:     	fmla.4s	v2, v18, v6
100005d98:     	fmla.4s	v1, v17, v5
100005d9c:     	subs	x9, x9, #0x1
100005da0:     	b.ne	0x100005d7c <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0x4c>
100005da4:     	faddp.2s	s5, v4
100005da8:     	mov	s6, v4[2]
100005dac:     	fadd	s5, s5, s6
100005db0:     	mov	s4, v4[3]
100005db4:     	fadd	s4, s5, s4
100005db8:     	fadd	s4, s4, s3
100005dbc:     	mov	s5, v3[1]
100005dc0:     	fadd	s4, s4, s5
100005dc4:     	mov	s5, v3[2]
100005dc8:     	fadd	s4, s4, s5
100005dcc:     	mov	s3, v3[3]
100005dd0:     	fadd	s3, s4, s3
100005dd4:     	fadd	s3, s3, s2
100005dd8:     	mov	s4, v2[1]
100005ddc:     	fadd	s3, s3, s4
100005de0:     	mov	s4, v2[2]
100005de4:     	fadd	s3, s3, s4
100005de8:     	mov	s2, v2[3]
100005dec:     	fadd	s2, s3, s2
100005df0:     	fadd	s2, s2, s1
100005df4:     	mov	s3, v1[1]
100005df8:     	fadd	s2, s2, s3
100005dfc:     	mov	s3, v1[2]
100005e00:     	fadd	s2, s2, s3
100005e04:     	mov	s1, v1[3]
100005e08:     	cbz	x8, 0x100005e34 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0x104>
100005e0c:     	lsl	x9, x1, #2
100005e10:     	and	x10, x9, #0xffffffffffffffc0
100005e14:     	add	x9, x0, x10
100005e18:     	add	x10, x2, x10
100005e1c:     	movi	d0, #0000000000000000
100005e20:     	ldr	s3, [x9], #0x4
100005e24:     	ldr	s4, [x10], #0x4
100005e28:     	fmadd	s0, s3, s4, s0
100005e2c:     	subs	x8, x8, #0x1
100005e30:     	b.ne	0x100005e20 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0xf0>
100005e34:     	fadd	s1, s1, s2
100005e38:     	fadd	s0, s1, s0
100005e3c:     	ldp	x29, x30, [sp, #0x40]
100005e40:     	add	sp, sp, #0x50
100005e44:     	ret
100005e48:     	str	xzr, [sp, #0x10]
100005e4c:     	adrp	x4, 0x100050000 <dyld_stub_binder+0x100050000>
100005e50:     	add	x4, x4, #0x470
100005e54:     	mov	x1, sp
100005e58:     	add	x2, sp, #0x8
100005e5c:     	add	x3, sp, #0x10
100005e60:     	mov	w0, #0x0                ; =0
100005e64:     	bl	0x100040240 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

