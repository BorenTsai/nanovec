000000010000637c <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E>:
10000637c:     	sub	sp, sp, #0x40
100006380:     	stp	x29, x30, [sp, #0x30]
100006384:     	add	x29, sp, #0x30
100006388:     	cmp	x3, x1
10000638c:     	b.lo	0x1000063e0 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x64>
100006390:     	cbz	x1, 0x1000063cc <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x50>
100006394:     	mov	x9, #0x0                ; =0
100006398:     	mov	x8, #0x0                ; =0
10000639c:     	b	0x1000063ac <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x30>
1000063a0:     	add	x9, x9, #0x1
1000063a4:     	cmp	x1, x9
1000063a8:     	b.eq	0x1000063d0 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x54>
1000063ac:     	ldrb	w10, [x0, x9]
1000063b0:     	cmp	w10, #0x3
1000063b4:     	b.ne	0x1000063a0 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x24>
1000063b8:     	cmp	x8, x3
1000063bc:     	b.hs	0x10000640c <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x90>
1000063c0:     	str	w9, [x2, x8, lsl #2]
1000063c4:     	add	x8, x8, #0x1
1000063c8:     	b	0x1000063a0 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x24>
1000063cc:     	mov	x8, #0x0                ; =0
1000063d0:     	mov	x0, x8
1000063d4:     	ldp	x29, x30, [sp, #0x30]
1000063d8:     	add	sp, sp, #0x40
1000063dc:     	ret
1000063e0:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
1000063e4:     	add	x8, x8, #0x2e0
1000063e8:     	mov	w9, #0x1                ; =1
1000063ec:     	stp	x8, x9, [sp]
1000063f0:     	mov	w8, #0x8                ; =8
1000063f4:     	stp	xzr, xzr, [sp, #0x18]
1000063f8:     	str	x8, [sp, #0x10]
1000063fc:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
100006400:     	add	x1, x1, #0x2f0
100006404:     	mov	x0, sp
100006408:     	bl	0x1000515e0 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
10000640c:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100006410:     	add	x2, x2, #0x308
100006414:     	mov	x0, x8
100006418:     	mov	x1, x3
10000641c:     	bl	0x1000513e8 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

0000000100006420 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E>:
100006420:     	sub	sp, sp, #0x40
100006424:     	stp	x29, x30, [sp, #0x30]
100006428:     	add	x29, sp, #0x30
10000642c:     	cmp	x5, x1
100006430:     	b.lo	0x10000648c <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x6c>
100006434:     	cbz	x1, 0x100006478 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x58>
100006438:     	mov	x9, #0x0                ; =0
10000643c:     	mov	x8, #0x0                ; =0
100006440:     	lsl	x10, x1, #2
100006444:     	b	0x100006454 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x34>
100006448:     	add	x9, x9, #0x1
10000644c:     	subs	x10, x10, #0x4
100006450:     	b.eq	0x10000647c <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x5c>
100006454:     	ldr	w11, [x0, x9, lsl #2]
100006458:     	sub	w11, w11, w2
10000645c:     	cmp	w11, w3
100006460:     	b.hs	0x100006448 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x28>
100006464:     	cmp	x8, x5
100006468:     	b.hs	0x1000064b8 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x98>
10000646c:     	str	w9, [x4, x8, lsl #2]
100006470:     	add	x8, x8, #0x1
100006474:     	b	0x100006448 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x28>
100006478:     	mov	x8, #0x0                ; =0
10000647c:     	mov	x0, x8
100006480:     	ldp	x29, x30, [sp, #0x30]
100006484:     	add	sp, sp, #0x40
100006488:     	ret
10000648c:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100006490:     	add	x8, x8, #0x2e0
100006494:     	mov	w9, #0x1                ; =1
100006498:     	stp	x8, x9, [sp]
10000649c:     	mov	w8, #0x8                ; =8
1000064a0:     	stp	xzr, xzr, [sp, #0x18]
1000064a4:     	str	x8, [sp, #0x10]
1000064a8:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
1000064ac:     	add	x1, x1, #0x2f0
1000064b0:     	mov	x0, sp
1000064b4:     	bl	0x1000515e0 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
1000064b8:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
1000064bc:     	add	x2, x2, #0x308
1000064c0:     	mov	x0, x8
1000064c4:     	mov	x1, x5
1000064c8:     	bl	0x1000513e8 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

