00000001000064cc <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E>:
1000064cc:     	sub	sp, sp, #0xd0
1000064d0:     	stp	d15, d14, [sp, #0x80]
1000064d4:     	stp	d13, d12, [sp, #0x90]
1000064d8:     	stp	d11, d10, [sp, #0xa0]
1000064dc:     	stp	d9, d8, [sp, #0xb0]
1000064e0:     	stp	x29, x30, [sp, #0xc0]
1000064e4:     	add	x29, sp, #0xc0
1000064e8:     	lsr	x8, x1, #6
1000064ec:     	tst	x1, #0x3f
1000064f0:     	cinc	x8, x8, ne
1000064f4:     	stp	x5, x8, [sp, #0x40]
1000064f8:     	cmp	x5, x8
1000064fc:     	b.ne	0x1000067f4 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x328>
100006500:     	cbz	x1, 0x1000067d8 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x30c>
100006504:     	cbz	x5, 0x1000067d8 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x30c>
100006508:     	mov	x10, #0x0               ; =0
10000650c:     	dup.4s	v0, w2
100006510:     	dup.4s	v1, w3
100006514:     	add	x8, x0, #0x20
100006518:     	mov	w9, #0x40               ; =64
10000651c:     	adrp	x11, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
100006520:     	ldr	q22, [x11, #0xed0]
100006524:     	mov	w11, #0x1               ; =1
100006528:     	dup.2d	v4, x11
10000652c:     	mov	w12, #0x3f              ; =63
100006530:     	dup.2d	v6, x12
100006534:     	mov	w13, #0x2               ; =2
100006538:     	dup.2d	v5, x13
10000653c:     	adrp	x13, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
100006540:     	ldr	q2, [x13, #0xec0]
100006544:     	stp	q2, q6, [sp]
100006548:     	mov	w13, #0x4               ; =4
10000654c:     	dup.2d	v7, x13
100006550:     	mov	w13, #0x8               ; =8
100006554:     	dup.2d	v16, x13
100006558:     	mov	w13, #0xc               ; =12
10000655c:     	dup.2d	v17, x13
100006560:     	mov	w13, #0x10              ; =16
100006564:     	dup.2d	v18, x13
100006568:     	mov	x13, x1
10000656c:     	stp	q4, q22, [sp, #0x20]
100006570:     	b	0x100006590 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xc4>
100006574:     	mov	x17, #0x0               ; =0
100006578:     	str	x17, [x4, x10, lsl #3]
10000657c:     	add	x10, x10, #0x1
100006580:     	add	x8, x8, #0x100
100006584:     	add	x0, x0, #0x100
100006588:     	cmp	x10, x5
10000658c:     	b.eq	0x1000067d8 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x30c>
100006590:     	mov	x14, x13
100006594:     	subs	x13, x13, #0x40
100006598:     	csel	x14, x14, x9, lo
10000659c:     	lsl	x16, x10, #6
1000065a0:     	subs	x15, x1, x16
1000065a4:     	cmp	x15, #0x40
1000065a8:     	csel	x15, x15, x9, lo
1000065ac:     	subs	x16, x1, x16
1000065b0:     	b.eq	0x100006574 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xa8>
1000065b4:     	cmp	x16, #0x2
1000065b8:     	b.hs	0x1000065c8 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xfc>
1000065bc:     	mov	x16, #0x0               ; =0
1000065c0:     	mov	x17, #0x0               ; =0
1000065c4:     	b	0x1000067b0 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2e4>
1000065c8:     	cmp	x16, #0x10
1000065cc:     	b.hs	0x1000065dc <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x110>
1000065d0:     	mov	x16, #0x0               ; =0
1000065d4:     	mov	x17, #0x0               ; =0
1000065d8:     	b	0x100006750 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x284>
1000065dc:     	movi.2d	v19, #0000000000000000
1000065e0:     	and	x17, x14, #0x70
1000065e4:     	movi.2d	v20, #0000000000000000
1000065e8:     	and	x16, x15, #0x70
1000065ec:     	mov	x6, x8
1000065f0:     	ldr	q27, [sp]
1000065f4:     	movi.2d	v23, #0000000000000000
1000065f8:     	movi.2d	v24, #0000000000000000
1000065fc:     	movi.2d	v21, #0000000000000000
100006600:     	movi.2d	v28, #0000000000000000
100006604:     	movi.2d	v25, #0000000000000000
100006608:     	movi.2d	v26, #0000000000000000
10000660c:     	add.2d	v29, v22, v7
100006610:     	add.2d	v30, v27, v7
100006614:     	add.2d	v31, v22, v16
100006618:     	add.2d	v8, v27, v16
10000661c:     	add.2d	v9, v22, v17
100006620:     	ldp	q10, q11, [x6, #-0x20]
100006624:     	sub.4s	v10, v10, v0
100006628:     	ldp	q12, q13, [x6], #0x40
10000662c:     	sub.4s	v11, v11, v0
100006630:     	sub.4s	v12, v12, v0
100006634:     	sub.4s	v13, v13, v0
100006638:     	cmhi.4s	v10, v1, v10
10000663c:     	ushll2.2d	v14, v10, #0x0
100006640:     	dup.2d	v15, x11
100006644:     	and.16b	v14, v14, v15
100006648:     	ushll.2d	v10, v10, #0x0
10000664c:     	and.16b	v10, v10, v15
100006650:     	cmhi.4s	v11, v1, v11
100006654:     	ushll2.2d	v6, v11, #0x0
100006658:     	and.16b	v6, v6, v15
10000665c:     	ushll.2d	v11, v11, #0x0
100006660:     	and.16b	v11, v11, v15
100006664:     	cmhi.4s	v12, v1, v12
100006668:     	ushll2.2d	v2, v12, #0x0
10000666c:     	and.16b	v2, v2, v15
100006670:     	ushll.2d	v12, v12, #0x0
100006674:     	and.16b	v12, v12, v15
100006678:     	cmhi.4s	v13, v1, v13
10000667c:     	ushll2.2d	v3, v13, #0x0
100006680:     	and.16b	v3, v3, v15
100006684:     	ushll.2d	v13, v13, #0x0
100006688:     	dup.2d	v4, x12
10000668c:     	and.16b	v13, v13, v15
100006690:     	and.16b	v15, v22, v4
100006694:     	ushl.2d	v10, v10, v15
100006698:     	add.2d	v15, v27, v17
10000669c:     	and.16b	v30, v30, v4
1000066a0:     	and.16b	v29, v29, v4
1000066a4:     	and.16b	v8, v8, v4
1000066a8:     	and.16b	v31, v31, v4
1000066ac:     	and.16b	v15, v15, v4
1000066b0:     	and.16b	v9, v9, v4
1000066b4:     	and.16b	v4, v27, v4
1000066b8:     	ushl.2d	v4, v14, v4
1000066bc:     	ushl.2d	v29, v11, v29
1000066c0:     	ushl.2d	v6, v6, v30
1000066c4:     	ushl.2d	v30, v12, v31
1000066c8:     	ushl.2d	v2, v2, v8
1000066cc:     	ushl.2d	v31, v13, v9
1000066d0:     	ushl.2d	v3, v3, v15
1000066d4:     	orr.16b	v20, v4, v20
1000066d8:     	orr.16b	v19, v10, v19
1000066dc:     	orr.16b	v24, v6, v24
1000066e0:     	orr.16b	v23, v29, v23
1000066e4:     	orr.16b	v28, v2, v28
1000066e8:     	orr.16b	v21, v30, v21
1000066ec:     	orr.16b	v26, v3, v26
1000066f0:     	orr.16b	v25, v31, v25
1000066f4:     	add.2d	v27, v27, v18
1000066f8:     	add.2d	v22, v22, v18
1000066fc:     	subs	x17, x17, #0x10
100006700:     	b.ne	0x10000660c <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x140>
100006704:     	orr.16b	v2, v23, v19
100006708:     	orr.16b	v3, v24, v20
10000670c:     	orr.16b	v3, v28, v3
100006710:     	orr.16b	v2, v21, v2
100006714:     	orr.16b	v2, v25, v2
100006718:     	orr.16b	v3, v26, v3
10000671c:     	orr.16b	v2, v2, v3
100006720:     	ext.16b	v3, v2, v2, #0x8
100006724:     	orr.8b	v2, v2, v3
100006728:     	fmov	x17, d2
10000672c:     	cmp	x15, x16
100006730:     	b.ne	0x100006740 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x274>
100006734:     	ldp	q4, q22, [sp, #0x20]
100006738:     	ldr	q6, [sp, #0x10]
10000673c:     	b	0x100006578 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xac>
100006740:     	tst	x15, #0xe
100006744:     	ldp	q4, q22, [sp, #0x20]
100006748:     	ldr	q6, [sp, #0x10]
10000674c:     	b.eq	0x1000067b0 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2e4>
100006750:     	and	x6, x14, #0x7e
100006754:     	dup.2d	v2, x16
100006758:     	sub	x6, x16, x6
10000675c:     	add	x7, x0, x16, lsl #2
100006760:     	and	x16, x15, #0x7e
100006764:     	movi.2d	v19, #0000000000000000
100006768:     	mov.d	v19[0], x17
10000676c:     	orr.16b	v20, v2, v22
100006770:     	ldr	d2, [x7], #0x8
100006774:     	sub.2s	v2, v2, v0
100006778:     	cmhi.2s	v2, v1, v2
10000677c:     	ushll.2d	v2, v2, #0x0
100006780:     	and.16b	v2, v2, v4
100006784:     	and.16b	v3, v20, v6
100006788:     	ushl.2d	v2, v2, v3
10000678c:     	orr.16b	v19, v2, v19
100006790:     	add.2d	v20, v20, v5
100006794:     	adds	x6, x6, #0x2
100006798:     	b.ne	0x100006770 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2a4>
10000679c:     	ext.16b	v2, v19, v19, #0x8
1000067a0:     	orr.8b	v2, v19, v2
1000067a4:     	fmov	x17, d2
1000067a8:     	cmp	x15, x16
1000067ac:     	b.eq	0x100006578 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xac>
1000067b0:     	ldr	w15, [x0, x16, lsl #2]
1000067b4:     	sub	w15, w15, w2
1000067b8:     	cmp	w15, w3
1000067bc:     	cset	w15, lo
1000067c0:     	lsl	x15, x15, x16
1000067c4:     	orr	x17, x15, x17
1000067c8:     	add	x16, x16, #0x1
1000067cc:     	cmp	x14, x16
1000067d0:     	b.ne	0x1000067b0 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2e4>
1000067d4:     	b	0x100006578 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xac>
1000067d8:     	ldp	x29, x30, [sp, #0xc0]
1000067dc:     	ldp	d9, d8, [sp, #0xb0]
1000067e0:     	ldp	d11, d10, [sp, #0xa0]
1000067e4:     	ldp	d13, d12, [sp, #0x90]
1000067e8:     	ldp	d15, d14, [sp, #0x80]
1000067ec:     	add	sp, sp, #0xd0
1000067f0:     	ret
1000067f4:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
1000067f8:     	add	x8, x8, #0x2a0
1000067fc:     	mov	w9, #0x1                ; =1
100006800:     	stp	x8, x9, [sp, #0x50]
100006804:     	mov	w8, #0x8                ; =8
100006808:     	stp	xzr, xzr, [sp, #0x68]
10000680c:     	str	x8, [sp, #0x60]
100006810:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
100006814:     	add	x4, x4, #0x320
100006818:     	add	x1, sp, #0x40
10000681c:     	add	x2, sp, #0x48
100006820:     	add	x3, sp, #0x50
100006824:     	mov	w0, #0x0                ; =0
100006828:     	bl	0x100051370 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

000000010000682c <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE>:
10000682c:     	sub	sp, sp, #0x110
100006830:     	stp	d15, d14, [sp, #0xb0]
100006834:     	stp	d13, d12, [sp, #0xc0]
100006838:     	stp	d11, d10, [sp, #0xd0]
10000683c:     	stp	d9, d8, [sp, #0xe0]
100006840:     	stp	x28, x27, [sp, #0xf0]
100006844:     	stp	x29, x30, [sp, #0x100]
100006848:     	add	x29, sp, #0x100
10000684c:     	lsr	x8, x1, #6
100006850:     	tst	x1, #0x3f
100006854:     	cinc	x8, x8, ne
100006858:     	stp	x3, x8, [sp, #0x70]
10000685c:     	cmp	x3, x8
100006860:     	b.ne	0x100006bac <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x380>
100006864:     	cbz	x1, 0x100006b8c <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x360>
100006868:     	cbz	x3, 0x100006b8c <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x360>
10000686c:     	mov	x9, #0x0                ; =0
100006870:     	mov	w8, #0x40               ; =64
100006874:     	adrp	x10, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
100006878:     	ldr	q26, [x10, #0xec0]
10000687c:     	adrp	x10, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
100006880:     	ldr	q1, [x10, #0xed0]
100006884:     	movi.4h	v2, #0x3
100006888:     	mov	w10, #0x1               ; =1
10000688c:     	dup.2d	v3, x10
100006890:     	mov	w11, #0x4               ; =4
100006894:     	dup.2d	v4, x11
100006898:     	mov	w11, #0x3f              ; =63
10000689c:     	adrp	x12, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
1000068a0:     	ldr	q0, [x12, #0xee0]
1000068a4:     	str	q0, [sp, #0x50]
1000068a8:     	adrp	x12, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
1000068ac:     	ldr	q0, [x12, #0xef0]
1000068b0:     	str	q0, [sp, #0x40]
1000068b4:     	adrp	x12, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
1000068b8:     	ldr	q0, [x12, #0xf00]
1000068bc:     	str	q0, [sp, #0x30]
1000068c0:     	adrp	x12, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
1000068c4:     	ldr	q0, [x12, #0xf10]
1000068c8:     	str	q0, [sp, #0x20]
1000068cc:     	adrp	x12, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
1000068d0:     	ldr	q0, [x12, #0xf20]
1000068d4:     	str	q0, [sp, #0x10]
1000068d8:     	adrp	x12, 0x100051000 <__ZN5alloc7raw_vec20RawVecInner$LT$A$GT$7reserve21do_reserve_and_handle17h9a9d83f4e206cde6E+0x50>
1000068dc:     	ldr	q0, [x12, #0xf30]
1000068e0:     	str	q0, [sp]
1000068e4:     	movi.16b	v19, #0x3
1000068e8:     	mov	w12, #0x10              ; =16
1000068ec:     	mov	x13, x1
1000068f0:     	dup.2d	v20, x11
1000068f4:     	str	q1, [sp, #0x60]
1000068f8:     	b	0x100006914 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xe8>
1000068fc:     	mov	x17, #0x0               ; =0
100006900:     	str	x17, [x2, x9, lsl #3]
100006904:     	add	x9, x9, #0x1
100006908:     	add	x0, x0, #0x40
10000690c:     	cmp	x9, x3
100006910:     	b.eq	0x100006b8c <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x360>
100006914:     	mov	x14, x13
100006918:     	subs	x13, x13, #0x40
10000691c:     	csel	x14, x14, x8, lo
100006920:     	lsl	x15, x9, #6
100006924:     	subs	x16, x1, x15
100006928:     	cmp	x16, #0x40
10000692c:     	csel	x16, x16, x8, lo
100006930:     	subs	x15, x1, x15
100006934:     	b.eq	0x1000068fc <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd0>
100006938:     	cmp	x15, #0x4
10000693c:     	b.hs	0x10000694c <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x120>
100006940:     	mov	x15, #0x0               ; =0
100006944:     	mov	x17, #0x0               ; =0
100006948:     	b	0x100006b68 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x33c>
10000694c:     	cmp	x15, #0x10
100006950:     	b.hs	0x100006960 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x134>
100006954:     	mov	x15, #0x0               ; =0
100006958:     	mov	x17, #0x0               ; =0
10000695c:     	b	0x100006ae0 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x2b4>
100006960:     	and	x17, x14, #0x70
100006964:     	and	x15, x16, #0x70
100006968:     	movi.2d	v21, #0000000000000000
10000696c:     	mov	x4, x0
100006970:     	mov.16b	v22, v1
100006974:     	movi.2d	v23, #0000000000000000
100006978:     	mov.16b	v1, v26
10000697c:     	ldp	q27, q28, [sp]
100006980:     	movi.2d	v24, #0000000000000000
100006984:     	ldp	q29, q31, [sp, #0x20]
100006988:     	movi.2d	v25, #0000000000000000
10000698c:     	ldp	q10, q12, [sp, #0x40]
100006990:     	movi.2d	v8, #0000000000000000
100006994:     	movi.2d	v30, #0000000000000000
100006998:     	movi.2d	v11, #0000000000000000
10000699c:     	movi.2d	v9, #0000000000000000
1000069a0:     	ldr	q13, [x4], #0x10
1000069a4:     	cmeq.16b	v13, v13, v19
1000069a8:     	ushll2.8h	v14, v13, #0x0
1000069ac:     	ushll2.4s	v15, v14, #0x0
1000069b0:     	ushll.2d	v5, v15, #0x0
1000069b4:     	dup.2d	v6, x10
1000069b8:     	and.16b	v5, v5, v6
1000069bc:     	ushll.4s	v14, v14, #0x0
1000069c0:     	ushll2.2d	v7, v14, #0x0
1000069c4:     	and.16b	v7, v7, v6
1000069c8:     	ushll.8h	v13, v13, #0x0
1000069cc:     	ushll2.4s	v16, v13, #0x0
1000069d0:     	ushll2.2d	v17, v16, #0x0
1000069d4:     	and.16b	v17, v17, v6
1000069d8:     	ushll2.2d	v15, v15, #0x0
1000069dc:     	and.16b	v15, v15, v6
1000069e0:     	ushll.2d	v14, v14, #0x0
1000069e4:     	and.16b	v14, v14, v6
1000069e8:     	ushll.2d	v16, v16, #0x0
1000069ec:     	and.16b	v16, v16, v6
1000069f0:     	ushll.4s	v13, v13, #0x0
1000069f4:     	ushll2.2d	v18, v13, #0x0
1000069f8:     	and.16b	v18, v18, v6
1000069fc:     	ushll.2d	v13, v13, #0x0
100006a00:     	dup.2d	v0, x11
100006a04:     	and.16b	v6, v13, v6
100006a08:     	and.16b	v13, v22, v0
100006a0c:     	ushl.2d	v6, v6, v13
100006a10:     	and.16b	v13, v26, v0
100006a14:     	ushl.2d	v18, v18, v13
100006a18:     	and.16b	v13, v27, v0
100006a1c:     	ushl.2d	v16, v16, v13
100006a20:     	and.16b	v13, v29, v0
100006a24:     	ushl.2d	v13, v14, v13
100006a28:     	and.16b	v14, v12, v0
100006a2c:     	ushl.2d	v14, v15, v14
100006a30:     	and.16b	v15, v28, v0
100006a34:     	ushl.2d	v17, v17, v15
100006a38:     	and.16b	v15, v31, v0
100006a3c:     	ushl.2d	v7, v7, v15
100006a40:     	and.16b	v0, v10, v0
100006a44:     	ushl.2d	v0, v5, v0
100006a48:     	orr.16b	v11, v0, v11
100006a4c:     	orr.16b	v30, v7, v30
100006a50:     	orr.16b	v25, v17, v25
100006a54:     	orr.16b	v9, v14, v9
100006a58:     	orr.16b	v8, v13, v8
100006a5c:     	orr.16b	v24, v16, v24
100006a60:     	orr.16b	v23, v18, v23
100006a64:     	orr.16b	v21, v6, v21
100006a68:     	dup.2d	v0, x12
100006a6c:     	add.2d	v27, v27, v0
100006a70:     	add.2d	v26, v26, v0
100006a74:     	add.2d	v22, v22, v0
100006a78:     	add.2d	v28, v28, v0
100006a7c:     	add.2d	v29, v29, v0
100006a80:     	add.2d	v31, v31, v0
100006a84:     	add.2d	v10, v10, v0
100006a88:     	add.2d	v12, v12, v0
100006a8c:     	subs	x17, x17, #0x10
100006a90:     	b.ne	0x1000069a0 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x174>
100006a94:     	orr.16b	v0, v21, v8
100006a98:     	orr.16b	v5, v24, v11
100006a9c:     	orr.16b	v0, v0, v5
100006aa0:     	orr.16b	v5, v23, v30
100006aa4:     	orr.16b	v6, v25, v9
100006aa8:     	orr.16b	v5, v5, v6
100006aac:     	orr.16b	v0, v0, v5
100006ab0:     	ext.16b	v5, v0, v0, #0x8
100006ab4:     	orr.8b	v0, v0, v5
100006ab8:     	fmov	x17, d0
100006abc:     	cmp	x16, x15
100006ac0:     	b.ne	0x100006ad0 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x2a4>
100006ac4:     	mov.16b	v26, v1
100006ac8:     	ldr	q1, [sp, #0x60]
100006acc:     	b	0x100006900 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd4>
100006ad0:     	tst	x16, #0xc
100006ad4:     	mov.16b	v26, v1
100006ad8:     	ldr	q1, [sp, #0x60]
100006adc:     	b.eq	0x100006b68 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x33c>
100006ae0:     	mov	x4, x15
100006ae4:     	and	x5, x14, #0x7c
100006ae8:     	and	x15, x16, #0x7c
100006aec:     	movi.2d	v21, #0000000000000000
100006af0:     	movi.2d	v22, #0000000000000000
100006af4:     	mov.d	v22[0], x17
100006af8:     	dup.2d	v0, x4
100006afc:     	orr.16b	v23, v0, v26
100006b00:     	orr.16b	v24, v0, v1
100006b04:     	ldr	s0, [x0, x4]
100006b08:     	ushll.8h	v0, v0, #0x0
100006b0c:     	cmeq.4h	v0, v0, v2
100006b10:     	ushll.4s	v0, v0, #0x0
100006b14:     	ushll2.2d	v5, v0, #0x0
100006b18:     	and.16b	v5, v5, v3
100006b1c:     	ushll.2d	v0, v0, #0x0
100006b20:     	and.16b	v0, v0, v3
100006b24:     	and.16b	v6, v23, v20
100006b28:     	and.16b	v7, v24, v20
100006b2c:     	ushl.2d	v0, v0, v7
100006b30:     	ushl.2d	v5, v5, v6
100006b34:     	orr.16b	v21, v5, v21
100006b38:     	orr.16b	v22, v0, v22
100006b3c:     	add	x4, x4, #0x4
100006b40:     	add.2d	v23, v23, v4
100006b44:     	add.2d	v24, v24, v4
100006b48:     	cmp	x5, x4
100006b4c:     	b.ne	0x100006b04 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x2d8>
100006b50:     	orr.16b	v0, v22, v21
100006b54:     	ext.16b	v5, v0, v0, #0x8
100006b58:     	orr.8b	v0, v0, v5
100006b5c:     	fmov	x17, d0
100006b60:     	cmp	x16, x15
100006b64:     	b.eq	0x100006900 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd4>
100006b68:     	ldrb	w16, [x0, x15]
100006b6c:     	cmp	w16, #0x3
100006b70:     	cset	w16, eq
100006b74:     	lsl	x16, x16, x15
100006b78:     	orr	x17, x16, x17
100006b7c:     	add	x15, x15, #0x1
100006b80:     	cmp	x14, x15
100006b84:     	b.ne	0x100006b68 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x33c>
100006b88:     	b	0x100006900 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd4>
100006b8c:     	ldp	x29, x30, [sp, #0x100]
100006b90:     	ldp	x28, x27, [sp, #0xf0]
100006b94:     	ldp	d9, d8, [sp, #0xe0]
100006b98:     	ldp	d11, d10, [sp, #0xd0]
100006b9c:     	ldp	d13, d12, [sp, #0xc0]
100006ba0:     	ldp	d15, d14, [sp, #0xb0]
100006ba4:     	add	sp, sp, #0x110
100006ba8:     	ret
100006bac:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100006bb0:     	add	x8, x8, #0x2a0
100006bb4:     	mov	w9, #0x1                ; =1
100006bb8:     	stp	x8, x9, [sp, #0x80]
100006bbc:     	mov	w8, #0x8                ; =8
100006bc0:     	stp	xzr, xzr, [sp, #0x98]
100006bc4:     	str	x8, [sp, #0x90]
100006bc8:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
100006bcc:     	add	x4, x4, #0x320
100006bd0:     	add	x1, sp, #0x70
100006bd4:     	add	x2, sp, #0x78
100006bd8:     	add	x3, sp, #0x80
100006bdc:     	mov	w0, #0x0                ; =0
100006be0:     	bl	0x100051370 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

