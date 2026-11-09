0000000100002610 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE>:
100002610:     	sub	sp, sp, #0x50
100002614:     	stp	x29, x30, [sp, #0x40]
100002618:     	add	x29, sp, #0x40
10000261c:     	stp	x1, x3, [sp]
100002620:     	cmp	x1, x3
100002624:     	b.ne	0x100002748 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x138>
100002628:     	cmp	x1, #0x10
10000262c:     	b.hs	0x100002648 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x38>
100002630:     	mov	x9, #0x0                ; =0
100002634:     	movi.2d	v0, #0000000000000000
100002638:     	movi.2d	v1, #0000000000000000
10000263c:     	movi.2d	v2, #0000000000000000
100002640:     	movi.2d	v3, #0000000000000000
100002644:     	b	0x1000026a8 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x98>
100002648:     	mov	x11, #0x0               ; =0
10000264c:     	add	x8, x2, #0x20
100002650:     	add	x10, x0, #0x20
100002654:     	movi.2d	v0, #0000000000000000
100002658:     	movi.2d	v1, #0000000000000000
10000265c:     	movi.2d	v2, #0000000000000000
100002660:     	movi.2d	v3, #0000000000000000
100002664:     	ldp	q4, q5, [x10, #-0x20]
100002668:     	ldp	q6, q7, [x8, #-0x20]
10000266c:     	fsub.4s	v4, v4, v6
100002670:     	fmla.4s	v3, v4, v4
100002674:     	fsub.4s	v4, v5, v7
100002678:     	fmla.4s	v2, v4, v4
10000267c:     	ldp	q4, q5, [x10], #0x40
100002680:     	ldp	q6, q7, [x8], #0x40
100002684:     	fsub.4s	v4, v4, v6
100002688:     	fmla.4s	v1, v4, v4
10000268c:     	fsub.4s	v4, v5, v7
100002690:     	add	x9, x11, #0x10
100002694:     	add	x12, x11, #0x20
100002698:     	fmla.4s	v0, v4, v4
10000269c:     	mov	x11, x9
1000026a0:     	cmp	x12, x1
1000026a4:     	b.ls	0x100002664 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x54>
1000026a8:     	orr	x8, x9, #0x4
1000026ac:     	cmp	x8, x1
1000026b0:     	b.ls	0x1000026bc <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xac>
1000026b4:     	mov	x8, x9
1000026b8:     	b	0x1000026ec <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xdc>
1000026bc:     	lsl	x8, x9, #2
1000026c0:     	add	x10, x2, x8
1000026c4:     	add	x11, x0, x8
1000026c8:     	ldr	q4, [x11], #0x10
1000026cc:     	ldr	q5, [x10], #0x10
1000026d0:     	fsub.4s	v4, v4, v5
1000026d4:     	fmla.4s	v3, v4, v4
1000026d8:     	add	x8, x9, #0x4
1000026dc:     	add	x12, x9, #0x8
1000026e0:     	mov	x9, x8
1000026e4:     	cmp	x12, x1
1000026e8:     	b.ls	0x1000026c8 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xb8>
1000026ec:     	cmp	x1, x8
1000026f0:     	b.lo	0x100002768 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x158>
1000026f4:     	movi	d4, #0000000000000000
1000026f8:     	subs	x9, x1, x8
1000026fc:     	b.eq	0x100002724 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x114>
100002700:     	lsl	x10, x8, #2
100002704:     	add	x8, x0, x10
100002708:     	add	x10, x2, x10
10000270c:     	ldr	s5, [x8], #0x4
100002710:     	ldr	s6, [x10], #0x4
100002714:     	fsub	s5, s5, s6
100002718:     	fmadd	s4, s5, s5, s4
10000271c:     	subs	x9, x9, #0x1
100002720:     	b.ne	0x10000270c <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xfc>
100002724:     	fadd.4s	v2, v2, v3
100002728:     	fadd.4s	v0, v0, v1
10000272c:     	fadd.4s	v0, v0, v2
100002730:     	faddp.4s	v0, v0, v0
100002734:     	faddp.2s	s0, v0
100002738:     	fadd	s0, s4, s0
10000273c:     	ldp	x29, x30, [sp, #0x40]
100002740:     	add	sp, sp, #0x50
100002744:     	ret
100002748:     	str	xzr, [sp, #0x10]
10000274c:     	adrp	x4, 0x10004c000 <dyld_stub_binder+0x10004c000>
100002750:     	add	x4, x4, #0x450
100002754:     	mov	x1, sp
100002758:     	add	x2, sp, #0x8
10000275c:     	add	x3, sp, #0x10
100002760:     	mov	w0, #0x0                ; =0
100002764:     	bl	0x10003c5bc <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
100002768:     	adrp	x3, 0x10004c000 <dyld_stub_binder+0x10004c000>
10000276c:     	add	x3, x3, #0x468
100002770:     	mov	x0, x8
100002774:     	mov	x2, x1
100002778:     	bl	0x10003c33c <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

