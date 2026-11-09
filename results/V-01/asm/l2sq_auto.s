0000000100005fbc <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E>:
100005fbc:     	sub	sp, sp, #0x50
100005fc0:     	stp	x29, x30, [sp, #0x40]
100005fc4:     	add	x29, sp, #0x40
100005fc8:     	stp	x1, x3, [sp]
100005fcc:     	cmp	x1, x3
100005fd0:     	b.ne	0x1000060f0 <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x134>
100005fd4:     	and	x8, x1, #0xf
100005fd8:     	movi	d0, #0000000000000000
100005fdc:     	movi	d1, #0000000000000000
100005fe0:     	movi	d2, #0000000000000000
100005fe4:     	cmp	x1, #0x10
100005fe8:     	b.lo	0x1000060ac <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0xf0>
100005fec:     	lsr	x9, x1, #4
100005ff0:     	movi.2d	v4, #0000000000000000
100005ff4:     	mov	x10, x2
100005ff8:     	mov	x11, x0
100005ffc:     	movi.2d	v3, #0000000000000000
100006000:     	movi.2d	v2, #0000000000000000
100006004:     	movi.2d	v1, #0000000000000000
100006008:     	ldp	q6, q5, [x11]
10000600c:     	ldp	q7, q16, [x11, #0x20]
100006010:     	ldp	q18, q17, [x10]
100006014:     	ldp	q19, q20, [x10, #0x20]
100006018:     	fsub.4s	v16, v16, v20
10000601c:     	fsub.4s	v6, v6, v18
100006020:     	fsub.4s	v5, v5, v17
100006024:     	fsub.4s	v7, v7, v19
100006028:     	fmla.4s	v2, v7, v7
10000602c:     	fmla.4s	v3, v5, v5
100006030:     	fmla.4s	v4, v6, v6
100006034:     	fmla.4s	v1, v16, v16
100006038:     	add	x11, x11, #0x40
10000603c:     	add	x10, x10, #0x40
100006040:     	subs	x9, x9, #0x1
100006044:     	b.ne	0x100006008 <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x4c>
100006048:     	faddp.2s	s5, v4
10000604c:     	mov	s6, v4[2]
100006050:     	fadd	s5, s5, s6
100006054:     	mov	s4, v4[3]
100006058:     	fadd	s4, s5, s4
10000605c:     	fadd	s4, s4, s3
100006060:     	mov	s5, v3[1]
100006064:     	fadd	s4, s4, s5
100006068:     	mov	s5, v3[2]
10000606c:     	fadd	s4, s4, s5
100006070:     	mov	s3, v3[3]
100006074:     	fadd	s3, s4, s3
100006078:     	fadd	s3, s3, s2
10000607c:     	mov	s4, v2[1]
100006080:     	fadd	s3, s3, s4
100006084:     	mov	s4, v2[2]
100006088:     	fadd	s3, s3, s4
10000608c:     	mov	s2, v2[3]
100006090:     	fadd	s2, s3, s2
100006094:     	fadd	s2, s2, s1
100006098:     	mov	s3, v1[1]
10000609c:     	fadd	s2, s2, s3
1000060a0:     	mov	s3, v1[2]
1000060a4:     	fadd	s2, s2, s3
1000060a8:     	mov	s1, v1[3]
1000060ac:     	cbz	x8, 0x1000060dc <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x120>
1000060b0:     	lsl	x9, x1, #2
1000060b4:     	and	x10, x9, #0xffffffffffffffc0
1000060b8:     	add	x9, x0, x10
1000060bc:     	add	x10, x2, x10
1000060c0:     	movi	d0, #0000000000000000
1000060c4:     	ldr	s3, [x9], #0x4
1000060c8:     	ldr	s4, [x10], #0x4
1000060cc:     	fsub	s3, s3, s4
1000060d0:     	fmadd	s0, s3, s3, s0
1000060d4:     	subs	x8, x8, #0x1
1000060d8:     	b.ne	0x1000060c4 <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x108>
1000060dc:     	fadd	s1, s1, s2
1000060e0:     	fadd	s0, s1, s0
1000060e4:     	ldp	x29, x30, [sp, #0x40]
1000060e8:     	add	sp, sp, #0x50
1000060ec:     	ret
1000060f0:     	str	xzr, [sp, #0x10]
1000060f4:     	adrp	x4, 0x100050000 <dyld_stub_binder+0x100050000>
1000060f8:     	add	x4, x4, #0x4b8
1000060fc:     	mov	x1, sp
100006100:     	add	x2, sp, #0x8
100006104:     	add	x3, sp, #0x10
100006108:     	mov	w0, #0x0                ; =0
10000610c:     	bl	0x100040240 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

