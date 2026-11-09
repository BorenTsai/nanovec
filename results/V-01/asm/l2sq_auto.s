00000001000024bc <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E>:
1000024bc:     	sub	sp, sp, #0x50
1000024c0:     	stp	x29, x30, [sp, #0x40]
1000024c4:     	add	x29, sp, #0x40
1000024c8:     	stp	x1, x3, [sp]
1000024cc:     	cmp	x1, x3
1000024d0:     	b.ne	0x1000025f0 <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x134>
1000024d4:     	and	x8, x1, #0xf
1000024d8:     	movi	d0, #0000000000000000
1000024dc:     	movi	d1, #0000000000000000
1000024e0:     	movi	d2, #0000000000000000
1000024e4:     	cmp	x1, #0x10
1000024e8:     	b.lo	0x1000025ac <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0xf0>
1000024ec:     	lsr	x9, x1, #4
1000024f0:     	movi.2d	v4, #0000000000000000
1000024f4:     	mov	x10, x2
1000024f8:     	mov	x11, x0
1000024fc:     	movi.2d	v3, #0000000000000000
100002500:     	movi.2d	v2, #0000000000000000
100002504:     	movi.2d	v1, #0000000000000000
100002508:     	ldp	q6, q5, [x11]
10000250c:     	ldp	q7, q16, [x11, #0x20]
100002510:     	ldp	q18, q17, [x10]
100002514:     	ldp	q19, q20, [x10, #0x20]
100002518:     	fsub.4s	v16, v16, v20
10000251c:     	fsub.4s	v6, v6, v18
100002520:     	fsub.4s	v5, v5, v17
100002524:     	fsub.4s	v7, v7, v19
100002528:     	fmla.4s	v2, v7, v7
10000252c:     	fmla.4s	v3, v5, v5
100002530:     	fmla.4s	v4, v6, v6
100002534:     	fmla.4s	v1, v16, v16
100002538:     	add	x11, x11, #0x40
10000253c:     	add	x10, x10, #0x40
100002540:     	subs	x9, x9, #0x1
100002544:     	b.ne	0x100002508 <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x4c>
100002548:     	faddp.2s	s5, v4
10000254c:     	mov	s6, v4[2]
100002550:     	fadd	s5, s5, s6
100002554:     	mov	s4, v4[3]
100002558:     	fadd	s4, s5, s4
10000255c:     	fadd	s4, s4, s3
100002560:     	mov	s5, v3[1]
100002564:     	fadd	s4, s4, s5
100002568:     	mov	s5, v3[2]
10000256c:     	fadd	s4, s4, s5
100002570:     	mov	s3, v3[3]
100002574:     	fadd	s3, s4, s3
100002578:     	fadd	s3, s3, s2
10000257c:     	mov	s4, v2[1]
100002580:     	fadd	s3, s3, s4
100002584:     	mov	s4, v2[2]
100002588:     	fadd	s3, s3, s4
10000258c:     	mov	s2, v2[3]
100002590:     	fadd	s2, s3, s2
100002594:     	fadd	s2, s2, s1
100002598:     	mov	s3, v1[1]
10000259c:     	fadd	s2, s2, s3
1000025a0:     	mov	s3, v1[2]
1000025a4:     	fadd	s2, s2, s3
1000025a8:     	mov	s1, v1[3]
1000025ac:     	cbz	x8, 0x1000025dc <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x120>
1000025b0:     	lsl	x9, x1, #2
1000025b4:     	and	x10, x9, #0xffffffffffffffc0
1000025b8:     	add	x9, x0, x10
1000025bc:     	add	x10, x2, x10
1000025c0:     	movi	d0, #0000000000000000
1000025c4:     	ldr	s3, [x9], #0x4
1000025c8:     	ldr	s4, [x10], #0x4
1000025cc:     	fsub	s3, s3, s4
1000025d0:     	fmadd	s0, s3, s3, s0
1000025d4:     	subs	x8, x8, #0x1
1000025d8:     	b.ne	0x1000025c4 <__ZN7nanovec7kernels9l2sq_auto17hdc05664d680dfee1E+0x108>
1000025dc:     	fadd	s1, s1, s2
1000025e0:     	fadd	s0, s1, s0
1000025e4:     	ldp	x29, x30, [sp, #0x40]
1000025e8:     	add	sp, sp, #0x50
1000025ec:     	ret
1000025f0:     	str	xzr, [sp, #0x10]
1000025f4:     	adrp	x4, 0x10004c000 <dyld_stub_binder+0x10004c000>
1000025f8:     	add	x4, x4, #0x438
1000025fc:     	mov	x1, sp
100002600:     	add	x2, sp, #0x8
100002604:     	add	x3, sp, #0x10
100002608:     	mov	w0, #0x0                ; =0
10000260c:     	bl	0x10003c5bc <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

