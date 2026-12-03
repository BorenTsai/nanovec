0000000100014948 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E>:
100014948:     	sub	sp, sp, #0x50
10001494c:     	stp	x29, x30, [sp, #0x40]
100014950:     	add	x29, sp, #0x40
100014954:     	stp	x1, x3, [sp]
100014958:     	cmp	x1, x3
10001495c:     	b.ne	0x100014b78 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x230>
100014960:     	cmp	x1, #0x20
100014964:     	b.hs	0x100014980 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x38>
100014968:     	mov	x8, #0x0                ; =0
10001496c:     	movi.2d	v1, #0000000000000000
100014970:     	movi.2d	v3, #0000000000000000
100014974:     	movi.2d	v2, #0000000000000000
100014978:     	movi.2d	v0, #0000000000000000
10001497c:     	b	0x1000149e4 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x9c>
100014980:     	mov	x8, #0x0                ; =0
100014984:     	movi.2d	v0, #0000000000000000
100014988:     	movi.2d	v2, #0000000000000000
10001498c:     	movi.2d	v3, #0000000000000000
100014990:     	movi.2d	v1, #0000000000000000
100014994:     	add	x9, x0, x8
100014998:     	add	x10, x2, x8
10001499c:     	ldp	q4, q5, [x9]
1000149a0:     	ldp	q6, q7, [x10]
1000149a4:     	uabd.16b	v4, v4, v6
1000149a8:     	umull.8h	v6, v4, v4
1000149ac:     	uadalp.4s	v1, v6
1000149b0:     	umull2.8h	v4, v4, v4
1000149b4:     	uadalp.4s	v3, v4
1000149b8:     	uabd.16b	v4, v5, v7
1000149bc:     	umull.8h	v5, v4, v4
1000149c0:     	uadalp.4s	v2, v5
1000149c4:     	umull2.8h	v4, v4, v4
1000149c8:     	uadalp.4s	v0, v4
1000149cc:     	add	x9, x8, #0x40
1000149d0:     	add	x8, x8, #0x20
1000149d4:     	cmp	x9, x1
1000149d8:     	b.ls	0x100014994 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x4c>
1000149dc:     	cmp	x8, x1
1000149e0:     	b.hi	0x100014b98 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x250>
1000149e4:     	subs	x10, x1, x8
1000149e8:     	b.ne	0x1000149f4 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0xac>
1000149ec:     	mov	w12, #0x0               ; =0
1000149f0:     	b	0x100014b50 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x208>
1000149f4:     	cmp	x10, #0x4
1000149f8:     	b.hs	0x100014a08 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0xc0>
1000149fc:     	mov	w12, #0x0               ; =0
100014a00:     	mov	x9, #0x0                ; =0
100014a04:     	b	0x100014b28 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1e0>
100014a08:     	cmp	x10, #0x20
100014a0c:     	b.hs	0x100014a1c <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0xd4>
100014a10:     	mov	x9, #0x0                ; =0
100014a14:     	mov	w12, #0x0               ; =0
100014a18:     	b	0x100014ad0 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x188>
100014a1c:     	and	x11, x1, #0x1f
100014a20:     	movi.2d	v4, #0000000000000000
100014a24:     	movi.2d	v5, #0000000000000000
100014a28:     	sub	x9, x10, x11
100014a2c:     	add	x12, x8, x11
100014a30:     	sub	x12, x12, x1
100014a34:     	add	x14, x8, #0x10
100014a38:     	add	x13, x2, x14
100014a3c:     	add	x14, x0, x14
100014a40:     	movi.2d	v6, #0000000000000000
100014a44:     	movi.2d	v7, #0000000000000000
100014a48:     	movi.2d	v16, #0000000000000000
100014a4c:     	movi.2d	v18, #0000000000000000
100014a50:     	movi.2d	v17, #0000000000000000
100014a54:     	movi.2d	v19, #0000000000000000
100014a58:     	ldp	q20, q21, [x14, #-0x10]
100014a5c:     	ldp	q22, q23, [x13, #-0x10]
100014a60:     	usubl.8h	v24, v20, v22
100014a64:     	usubl2.8h	v20, v20, v22
100014a68:     	usubl.8h	v22, v21, v23
100014a6c:     	usubl2.8h	v21, v21, v23
100014a70:     	smlal2.4s	v7, v20, v20
100014a74:     	smlal.4s	v6, v20, v20
100014a78:     	smlal2.4s	v5, v24, v24
100014a7c:     	smlal.4s	v4, v24, v24
100014a80:     	smlal2.4s	v19, v21, v21
100014a84:     	smlal.4s	v17, v21, v21
100014a88:     	smlal2.4s	v18, v22, v22
100014a8c:     	smlal.4s	v16, v22, v22
100014a90:     	add	x13, x13, #0x20
100014a94:     	add	x14, x14, #0x20
100014a98:     	adds	x12, x12, #0x20
100014a9c:     	b.ne	0x100014a58 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x110>
100014aa0:     	add.4s	v5, v18, v5
100014aa4:     	add.4s	v7, v19, v7
100014aa8:     	add.4s	v4, v16, v4
100014aac:     	add.4s	v6, v17, v6
100014ab0:     	add.4s	v4, v4, v6
100014ab4:     	add.4s	v5, v5, v7
100014ab8:     	add.4s	v4, v4, v5
100014abc:     	addv.4s	s4, v4
100014ac0:     	fmov	w12, s4
100014ac4:     	cbz	x11, 0x100014b50 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x208>
100014ac8:     	cmp	x11, #0x4
100014acc:     	b.lo	0x100014b28 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1e0>
100014ad0:     	mov	x13, x9
100014ad4:     	and	x11, x1, #0x3
100014ad8:     	sub	x9, x10, x11
100014adc:     	movi.2d	v4, #0000000000000000
100014ae0:     	mov.s	v4[0], w12
100014ae4:     	sub	x10, x1, x13
100014ae8:     	sub	x10, x10, x8
100014aec:     	sub	x10, x10, x11
100014af0:     	add	x13, x8, x13
100014af4:     	add	x12, x2, x13
100014af8:     	add	x13, x0, x13
100014afc:     	ldr	s5, [x13], #0x4
100014b00:     	ushll.8h	v5, v5, #0x0
100014b04:     	ldr	s6, [x12], #0x4
100014b08:     	ushll.8h	v6, v6, #0x0
100014b0c:     	usubl.4s	v5, v5, v6
100014b10:     	mla.4s	v4, v5, v5
100014b14:     	subs	x10, x10, #0x4
100014b18:     	b.ne	0x100014afc <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1b4>
100014b1c:     	addv.4s	s4, v4
100014b20:     	fmov	w12, s4
100014b24:     	cbz	x11, 0x100014b50 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x208>
100014b28:     	add	x10, x9, x8
100014b2c:     	add	x8, x0, x10
100014b30:     	add	x9, x2, x10
100014b34:     	sub	x10, x10, x1
100014b38:     	ldrb	w11, [x8], #0x1
100014b3c:     	ldrb	w13, [x9], #0x1
100014b40:     	sub	w11, w11, w13
100014b44:     	madd	w12, w11, w11, w12
100014b48:     	adds	x10, x10, #0x1
100014b4c:     	b.lo	0x100014b38 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1f0>
100014b50:     	add.4s	v1, v3, v1
100014b54:     	add.4s	v0, v2, v0
100014b58:     	add.4s	v0, v1, v0
100014b5c:     	addv.4s	s0, v0
100014b60:     	fmov	w8, s0
100014b64:     	add	w8, w12, w8
100014b68:     	ucvtf	s0, w8
100014b6c:     	ldp	x29, x30, [sp, #0x40]
100014b70:     	add	sp, sp, #0x50
100014b74:     	ret
100014b78:     	str	xzr, [sp, #0x10]
100014b7c:     	adrp	x4, 0x100074000 <dyld_stub_binder+0x100074000>
100014b80:     	add	x4, x4, #0x878
100014b84:     	mov	x1, sp
100014b88:     	add	x2, sp, #0x8
100014b8c:     	add	x3, sp, #0x10
100014b90:     	mov	w0, #0x0                ; =0
100014b94:     	bl	0x10005ef64 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
100014b98:     	adrp	x3, 0x100074000 <dyld_stub_binder+0x100074000>
100014b9c:     	add	x3, x3, #0x890
100014ba0:     	mov	x0, x8
100014ba4:     	mov	x2, x1
100014ba8:     	bl	0x10005ece4 <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

