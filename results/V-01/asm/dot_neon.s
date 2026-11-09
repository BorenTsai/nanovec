0000000100002368 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE>:
100002368:     	sub	sp, sp, #0x50
10000236c:     	stp	x29, x30, [sp, #0x40]
100002370:     	add	x29, sp, #0x40
100002374:     	stp	x1, x3, [sp]
100002378:     	cmp	x1, x3
10000237c:     	b.ne	0x100002488 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x120>
100002380:     	cmp	x1, #0x10
100002384:     	b.hs	0x1000023a0 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x38>
100002388:     	mov	x9, #0x0                ; =0
10000238c:     	movi.2d	v0, #0000000000000000
100002390:     	movi.2d	v1, #0000000000000000
100002394:     	movi.2d	v2, #0000000000000000
100002398:     	movi.2d	v3, #0000000000000000
10000239c:     	b	0x1000023f0 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x88>
1000023a0:     	mov	x11, #0x0               ; =0
1000023a4:     	add	x8, x2, #0x20
1000023a8:     	add	x10, x0, #0x20
1000023ac:     	movi.2d	v0, #0000000000000000
1000023b0:     	movi.2d	v1, #0000000000000000
1000023b4:     	movi.2d	v2, #0000000000000000
1000023b8:     	movi.2d	v3, #0000000000000000
1000023bc:     	ldp	q4, q5, [x10, #-0x20]
1000023c0:     	ldp	q6, q7, [x8, #-0x20]
1000023c4:     	fmla.4s	v3, v6, v4
1000023c8:     	fmla.4s	v2, v7, v5
1000023cc:     	ldp	q4, q5, [x10], #0x40
1000023d0:     	ldp	q6, q7, [x8], #0x40
1000023d4:     	fmla.4s	v1, v6, v4
1000023d8:     	add	x9, x11, #0x10
1000023dc:     	add	x12, x11, #0x20
1000023e0:     	fmla.4s	v0, v7, v5
1000023e4:     	mov	x11, x9
1000023e8:     	cmp	x12, x1
1000023ec:     	b.ls	0x1000023bc <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x54>
1000023f0:     	orr	x8, x9, #0x4
1000023f4:     	cmp	x8, x1
1000023f8:     	b.ls	0x100002404 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x9c>
1000023fc:     	mov	x8, x9
100002400:     	b	0x100002430 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xc8>
100002404:     	lsl	x8, x9, #2
100002408:     	add	x10, x2, x8
10000240c:     	add	x11, x0, x8
100002410:     	ldr	q4, [x11], #0x10
100002414:     	ldr	q5, [x10], #0x10
100002418:     	fmla.4s	v3, v5, v4
10000241c:     	add	x8, x9, #0x4
100002420:     	add	x12, x9, #0x8
100002424:     	mov	x9, x8
100002428:     	cmp	x12, x1
10000242c:     	b.ls	0x100002410 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xa8>
100002430:     	cmp	x1, x8
100002434:     	b.lo	0x1000024a8 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0x140>
100002438:     	movi	d4, #0000000000000000
10000243c:     	subs	x9, x1, x8
100002440:     	b.eq	0x100002464 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xfc>
100002444:     	lsl	x10, x8, #2
100002448:     	add	x8, x0, x10
10000244c:     	add	x10, x2, x10
100002450:     	ldr	s5, [x8], #0x4
100002454:     	ldr	s6, [x10], #0x4
100002458:     	fmadd	s4, s5, s6, s4
10000245c:     	subs	x9, x9, #0x1
100002460:     	b.ne	0x100002450 <__ZN7nanovec7kernels8dot_neon17h0946310e7e699ebcE+0xe8>
100002464:     	fadd.4s	v2, v2, v3
100002468:     	fadd.4s	v0, v0, v1
10000246c:     	fadd.4s	v0, v0, v2
100002470:     	faddp.4s	v0, v0, v0
100002474:     	faddp.2s	s0, v0
100002478:     	fadd	s0, s4, s0
10000247c:     	ldp	x29, x30, [sp, #0x40]
100002480:     	add	sp, sp, #0x50
100002484:     	ret
100002488:     	str	xzr, [sp, #0x10]
10000248c:     	adrp	x4, 0x10004c000 <dyld_stub_binder+0x10004c000>
100002490:     	add	x4, x4, #0x408
100002494:     	mov	x1, sp
100002498:     	add	x2, sp, #0x8
10000249c:     	add	x3, sp, #0x10
1000024a0:     	mov	w0, #0x0                ; =0
1000024a4:     	bl	0x10003c5bc <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
1000024a8:     	adrp	x3, 0x10004c000 <dyld_stub_binder+0x10004c000>
1000024ac:     	add	x3, x3, #0x420
1000024b0:     	mov	x0, x8
1000024b4:     	mov	x2, x1
1000024b8:     	bl	0x10003c33c <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

