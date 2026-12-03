0000000100013194 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E>:
100013194:     	sub	sp, sp, #0x50
100013198:     	stp	x29, x30, [sp, #0x40]
10001319c:     	add	x29, sp, #0x40
1000131a0:     	stp	x1, x3, [sp]
1000131a4:     	cmp	x1, x3
1000131a8:     	b.ne	0x1000133c4 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x230>
1000131ac:     	cmp	x1, #0x20
1000131b0:     	b.hs	0x1000131cc <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x38>
1000131b4:     	mov	x8, #0x0                ; =0
1000131b8:     	movi.2d	v1, #0000000000000000
1000131bc:     	movi.2d	v3, #0000000000000000
1000131c0:     	movi.2d	v2, #0000000000000000
1000131c4:     	movi.2d	v0, #0000000000000000
1000131c8:     	b	0x100013230 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x9c>
1000131cc:     	mov	x8, #0x0                ; =0
1000131d0:     	movi.2d	v0, #0000000000000000
1000131d4:     	movi.2d	v2, #0000000000000000
1000131d8:     	movi.2d	v3, #0000000000000000
1000131dc:     	movi.2d	v1, #0000000000000000
1000131e0:     	add	x9, x0, x8
1000131e4:     	add	x10, x2, x8
1000131e8:     	ldp	q4, q5, [x9]
1000131ec:     	ldp	q6, q7, [x10]
1000131f0:     	uabd.16b	v4, v4, v6
1000131f4:     	umull.8h	v6, v4, v4
1000131f8:     	uadalp.4s	v1, v6
1000131fc:     	umull2.8h	v4, v4, v4
100013200:     	uadalp.4s	v3, v4
100013204:     	uabd.16b	v4, v5, v7
100013208:     	umull.8h	v5, v4, v4
10001320c:     	uadalp.4s	v2, v5
100013210:     	umull2.8h	v4, v4, v4
100013214:     	uadalp.4s	v0, v4
100013218:     	add	x9, x8, #0x40
10001321c:     	add	x8, x8, #0x20
100013220:     	cmp	x9, x1
100013224:     	b.ls	0x1000131e0 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x4c>
100013228:     	cmp	x8, x1
10001322c:     	b.hi	0x1000133e4 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x250>
100013230:     	subs	x10, x1, x8
100013234:     	b.ne	0x100013240 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0xac>
100013238:     	mov	w12, #0x0               ; =0
10001323c:     	b	0x10001339c <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x208>
100013240:     	cmp	x10, #0x4
100013244:     	b.hs	0x100013254 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0xc0>
100013248:     	mov	w12, #0x0               ; =0
10001324c:     	mov	x9, #0x0                ; =0
100013250:     	b	0x100013374 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1e0>
100013254:     	cmp	x10, #0x20
100013258:     	b.hs	0x100013268 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0xd4>
10001325c:     	mov	x9, #0x0                ; =0
100013260:     	mov	w12, #0x0               ; =0
100013264:     	b	0x10001331c <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x188>
100013268:     	and	x11, x1, #0x1f
10001326c:     	movi.2d	v4, #0000000000000000
100013270:     	movi.2d	v5, #0000000000000000
100013274:     	sub	x9, x10, x11
100013278:     	add	x12, x8, x11
10001327c:     	sub	x12, x12, x1
100013280:     	add	x14, x8, #0x10
100013284:     	add	x13, x2, x14
100013288:     	add	x14, x0, x14
10001328c:     	movi.2d	v6, #0000000000000000
100013290:     	movi.2d	v7, #0000000000000000
100013294:     	movi.2d	v16, #0000000000000000
100013298:     	movi.2d	v18, #0000000000000000
10001329c:     	movi.2d	v17, #0000000000000000
1000132a0:     	movi.2d	v19, #0000000000000000
1000132a4:     	ldp	q20, q21, [x14, #-0x10]
1000132a8:     	ldp	q22, q23, [x13, #-0x10]
1000132ac:     	usubl.8h	v24, v20, v22
1000132b0:     	usubl2.8h	v20, v20, v22
1000132b4:     	usubl.8h	v22, v21, v23
1000132b8:     	usubl2.8h	v21, v21, v23
1000132bc:     	smlal2.4s	v7, v20, v20
1000132c0:     	smlal.4s	v6, v20, v20
1000132c4:     	smlal2.4s	v5, v24, v24
1000132c8:     	smlal.4s	v4, v24, v24
1000132cc:     	smlal2.4s	v19, v21, v21
1000132d0:     	smlal.4s	v17, v21, v21
1000132d4:     	smlal2.4s	v18, v22, v22
1000132d8:     	smlal.4s	v16, v22, v22
1000132dc:     	add	x13, x13, #0x20
1000132e0:     	add	x14, x14, #0x20
1000132e4:     	adds	x12, x12, #0x20
1000132e8:     	b.ne	0x1000132a4 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x110>
1000132ec:     	add.4s	v5, v18, v5
1000132f0:     	add.4s	v7, v19, v7
1000132f4:     	add.4s	v4, v16, v4
1000132f8:     	add.4s	v6, v17, v6
1000132fc:     	add.4s	v4, v4, v6
100013300:     	add.4s	v5, v5, v7
100013304:     	add.4s	v4, v4, v5
100013308:     	addv.4s	s4, v4
10001330c:     	fmov	w12, s4
100013310:     	cbz	x11, 0x10001339c <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x208>
100013314:     	cmp	x11, #0x4
100013318:     	b.lo	0x100013374 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1e0>
10001331c:     	mov	x13, x9
100013320:     	and	x11, x1, #0x3
100013324:     	sub	x9, x10, x11
100013328:     	movi.2d	v4, #0000000000000000
10001332c:     	mov.s	v4[0], w12
100013330:     	sub	x10, x1, x13
100013334:     	sub	x10, x10, x8
100013338:     	sub	x10, x10, x11
10001333c:     	add	x13, x8, x13
100013340:     	add	x12, x2, x13
100013344:     	add	x13, x0, x13
100013348:     	ldr	s5, [x13], #0x4
10001334c:     	ushll.8h	v5, v5, #0x0
100013350:     	ldr	s6, [x12], #0x4
100013354:     	ushll.8h	v6, v6, #0x0
100013358:     	usubl.4s	v5, v5, v6
10001335c:     	mla.4s	v4, v5, v5
100013360:     	subs	x10, x10, #0x4
100013364:     	b.ne	0x100013348 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1b4>
100013368:     	addv.4s	s4, v4
10001336c:     	fmov	w12, s4
100013370:     	cbz	x11, 0x10001339c <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x208>
100013374:     	add	x10, x9, x8
100013378:     	add	x8, x0, x10
10001337c:     	add	x9, x2, x10
100013380:     	sub	x10, x10, x1
100013384:     	ldrb	w11, [x8], #0x1
100013388:     	ldrb	w13, [x9], #0x1
10001338c:     	sub	w11, w11, w13
100013390:     	madd	w12, w11, w11, w12
100013394:     	adds	x10, x10, #0x1
100013398:     	b.lo	0x100013384 <__ZN7nanovec2sq7l2sq_u817h881d91892f49cf60E+0x1f0>
10001339c:     	add.4s	v1, v3, v1
1000133a0:     	add.4s	v0, v2, v0
1000133a4:     	add.4s	v0, v1, v0
1000133a8:     	addv.4s	s0, v0
1000133ac:     	fmov	w8, s0
1000133b0:     	add	w8, w12, w8
1000133b4:     	ucvtf	s0, w8
1000133b8:     	ldp	x29, x30, [sp, #0x40]
1000133bc:     	add	sp, sp, #0x50
1000133c0:     	ret
1000133c4:     	str	xzr, [sp, #0x10]
1000133c8:     	adrp	x4, 0x100070000 <dyld_stub_binder+0x100070000>
1000133cc:     	add	x4, x4, #0xc30
1000133d0:     	mov	x1, sp
1000133d4:     	add	x2, sp, #0x8
1000133d8:     	add	x3, sp, #0x10
1000133dc:     	mov	w0, #0x0                ; =0
1000133e0:     	bl	0x10005b174 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
1000133e4:     	adrp	x3, 0x100070000 <dyld_stub_binder+0x100070000>
1000133e8:     	add	x3, x3, #0xc48
1000133ec:     	mov	x0, x8
1000133f0:     	mov	x2, x1
1000133f4:     	bl	0x10005aef4 <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

