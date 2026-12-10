0000000100009538 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E>:
100009538:     	sub	sp, sp, #0x40
10000953c:     	stp	x29, x30, [sp, #0x30]
100009540:     	add	x29, sp, #0x30
100009544:     	cmp	x3, x1
100009548:     	b.lo	0x100009594 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x5c>
10000954c:     	cbz	x1, 0x100009580 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x48>
100009550:     	mov	x9, #0x0                ; =0
100009554:     	mov	x8, #0x0                ; =0
100009558:     	cmp	x8, x3
10000955c:     	b.hs	0x1000095c0 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x88>
100009560:     	ldrb	w10, [x0, x9]
100009564:     	str	w9, [x2, x8, lsl #2]
100009568:     	cmp	w10, #0x3
10000956c:     	cinc	x8, x8, eq
100009570:     	add	x9, x9, #0x1
100009574:     	cmp	x1, x9
100009578:     	b.ne	0x100009558 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x20>
10000957c:     	b	0x100009584 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x4c>
100009580:     	mov	x8, #0x0                ; =0
100009584:     	mov	x0, x8
100009588:     	ldp	x29, x30, [sp, #0x30]
10000958c:     	add	sp, sp, #0x40
100009590:     	ret
100009594:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100009598:     	add	x8, x8, #0x1b0
10000959c:     	mov	w9, #0x1                ; =1
1000095a0:     	stp	x8, x9, [sp]
1000095a4:     	mov	w8, #0x8                ; =8
1000095a8:     	stp	xzr, xzr, [sp, #0x18]
1000095ac:     	str	x8, [sp, #0x10]
1000095b0:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
1000095b4:     	add	x1, x1, #0x208
1000095b8:     	mov	x0, sp
1000095bc:     	bl	0x100051380 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
1000095c0:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
1000095c4:     	add	x2, x2, #0x220
1000095c8:     	mov	x0, x8
1000095cc:     	mov	x1, x3
1000095d0:     	bl	0x100051188 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

00000001000095d4 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E>:
1000095d4:     	sub	sp, sp, #0x40
1000095d8:     	stp	x29, x30, [sp, #0x30]
1000095dc:     	add	x29, sp, #0x30
1000095e0:     	cmp	x5, x1
1000095e4:     	b.lo	0x100009638 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x64>
1000095e8:     	cbz	x1, 0x100009624 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x50>
1000095ec:     	mov	x9, #0x0                ; =0
1000095f0:     	mov	x8, #0x0                ; =0
1000095f4:     	lsl	x10, x1, #2
1000095f8:     	cmp	x8, x5
1000095fc:     	b.hs	0x100009664 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x90>
100009600:     	ldr	w11, [x0, x9, lsl #2]
100009604:     	str	w9, [x4, x8, lsl #2]
100009608:     	sub	w11, w11, w2
10000960c:     	cmp	w11, w3
100009610:     	cinc	x8, x8, lo
100009614:     	add	x9, x9, #0x1
100009618:     	subs	x10, x10, #0x4
10000961c:     	b.ne	0x1000095f8 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x24>
100009620:     	b	0x100009628 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x54>
100009624:     	mov	x8, #0x0                ; =0
100009628:     	mov	x0, x8
10000962c:     	ldp	x29, x30, [sp, #0x30]
100009630:     	add	sp, sp, #0x40
100009634:     	ret
100009638:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
10000963c:     	add	x8, x8, #0x1b0
100009640:     	mov	w9, #0x1                ; =1
100009644:     	stp	x8, x9, [sp]
100009648:     	mov	w8, #0x8                ; =8
10000964c:     	stp	xzr, xzr, [sp, #0x18]
100009650:     	str	x8, [sp, #0x10]
100009654:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
100009658:     	add	x1, x1, #0x208
10000965c:     	mov	x0, sp
100009660:     	bl	0x100051380 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
100009664:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100009668:     	add	x2, x2, #0x220
10000966c:     	mov	x0, x8
100009670:     	mov	x1, x5
100009674:     	bl	0x100051188 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

