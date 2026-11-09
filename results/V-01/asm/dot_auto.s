0000000100002230 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E>:
100002230:     	sub	sp, sp, #0x50
100002234:     	stp	x29, x30, [sp, #0x40]
100002238:     	add	x29, sp, #0x40
10000223c:     	stp	x1, x3, [sp]
100002240:     	cmp	x1, x3
100002244:     	b.ne	0x100002348 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0x118>
100002248:     	and	x8, x1, #0xf
10000224c:     	movi	d0, #0000000000000000
100002250:     	movi	d1, #0000000000000000
100002254:     	movi	d2, #0000000000000000
100002258:     	cmp	x1, #0x10
10000225c:     	b.lo	0x100002308 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0xd8>
100002260:     	lsr	x9, x1, #4
100002264:     	movi.2d	v4, #0000000000000000
100002268:     	mov	x10, x2
10000226c:     	mov	x11, x0
100002270:     	movi.2d	v3, #0000000000000000
100002274:     	movi.2d	v2, #0000000000000000
100002278:     	movi.2d	v1, #0000000000000000
10000227c:     	ldp	q6, q5, [x11, #0x20]
100002280:     	ldp	q7, q16, [x11], #0x40
100002284:     	ldp	q18, q17, [x10, #0x20]
100002288:     	ldp	q19, q20, [x10], #0x40
10000228c:     	fmla.4s	v3, v20, v16
100002290:     	fmla.4s	v4, v19, v7
100002294:     	fmla.4s	v2, v18, v6
100002298:     	fmla.4s	v1, v17, v5
10000229c:     	subs	x9, x9, #0x1
1000022a0:     	b.ne	0x10000227c <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0x4c>
1000022a4:     	faddp.2s	s5, v4
1000022a8:     	mov	s6, v4[2]
1000022ac:     	fadd	s5, s5, s6
1000022b0:     	mov	s4, v4[3]
1000022b4:     	fadd	s4, s5, s4
1000022b8:     	fadd	s4, s4, s3
1000022bc:     	mov	s5, v3[1]
1000022c0:     	fadd	s4, s4, s5
1000022c4:     	mov	s5, v3[2]
1000022c8:     	fadd	s4, s4, s5
1000022cc:     	mov	s3, v3[3]
1000022d0:     	fadd	s3, s4, s3
1000022d4:     	fadd	s3, s3, s2
1000022d8:     	mov	s4, v2[1]
1000022dc:     	fadd	s3, s3, s4
1000022e0:     	mov	s4, v2[2]
1000022e4:     	fadd	s3, s3, s4
1000022e8:     	mov	s2, v2[3]
1000022ec:     	fadd	s2, s3, s2
1000022f0:     	fadd	s2, s2, s1
1000022f4:     	mov	s3, v1[1]
1000022f8:     	fadd	s2, s2, s3
1000022fc:     	mov	s3, v1[2]
100002300:     	fadd	s2, s2, s3
100002304:     	mov	s1, v1[3]
100002308:     	cbz	x8, 0x100002334 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0x104>
10000230c:     	lsl	x9, x1, #2
100002310:     	and	x10, x9, #0xffffffffffffffc0
100002314:     	add	x9, x0, x10
100002318:     	add	x10, x2, x10
10000231c:     	movi	d0, #0000000000000000
100002320:     	ldr	s3, [x9], #0x4
100002324:     	ldr	s4, [x10], #0x4
100002328:     	fmadd	s0, s3, s4, s0
10000232c:     	subs	x8, x8, #0x1
100002330:     	b.ne	0x100002320 <__ZN7nanovec7kernels8dot_auto17h080175403d4eb7b3E+0xf0>
100002334:     	fadd	s1, s1, s2
100002338:     	fadd	s0, s1, s0
10000233c:     	ldp	x29, x30, [sp, #0x40]
100002340:     	add	sp, sp, #0x50
100002344:     	ret
100002348:     	str	xzr, [sp, #0x10]
10000234c:     	adrp	x4, 0x10004c000 <dyld_stub_binder+0x10004c000>
100002350:     	add	x4, x4, #0x3f0
100002354:     	mov	x1, sp
100002358:     	add	x2, sp, #0x8
10000235c:     	add	x3, sp, #0x10
100002360:     	mov	w0, #0x0                ; =0
100002364:     	bl	0x10003c5bc <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

