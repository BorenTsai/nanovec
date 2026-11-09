0000000100006110 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE>:
100006110:     	sub	sp, sp, #0x50
100006114:     	stp	x29, x30, [sp, #0x40]
100006118:     	add	x29, sp, #0x40
10000611c:     	stp	x1, x3, [sp]
100006120:     	cmp	x1, x3
100006124:     	b.ne	0x100006248 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x138>
100006128:     	cmp	x1, #0x10
10000612c:     	b.hs	0x100006148 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x38>
100006130:     	mov	x9, #0x0                ; =0
100006134:     	movi.2d	v0, #0000000000000000
100006138:     	movi.2d	v1, #0000000000000000
10000613c:     	movi.2d	v2, #0000000000000000
100006140:     	movi.2d	v3, #0000000000000000
100006144:     	b	0x1000061a8 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x98>
100006148:     	mov	x11, #0x0               ; =0
10000614c:     	add	x8, x2, #0x20
100006150:     	add	x10, x0, #0x20
100006154:     	movi.2d	v0, #0000000000000000
100006158:     	movi.2d	v1, #0000000000000000
10000615c:     	movi.2d	v2, #0000000000000000
100006160:     	movi.2d	v3, #0000000000000000
100006164:     	ldp	q4, q5, [x10, #-0x20]
100006168:     	ldp	q6, q7, [x8, #-0x20]
10000616c:     	fsub.4s	v4, v4, v6
100006170:     	fmla.4s	v3, v4, v4
100006174:     	fsub.4s	v4, v5, v7
100006178:     	fmla.4s	v2, v4, v4
10000617c:     	ldp	q4, q5, [x10], #0x40
100006180:     	ldp	q6, q7, [x8], #0x40
100006184:     	fsub.4s	v4, v4, v6
100006188:     	fmla.4s	v1, v4, v4
10000618c:     	fsub.4s	v4, v5, v7
100006190:     	add	x9, x11, #0x10
100006194:     	add	x12, x11, #0x20
100006198:     	fmla.4s	v0, v4, v4
10000619c:     	mov	x11, x9
1000061a0:     	cmp	x12, x1
1000061a4:     	b.ls	0x100006164 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x54>
1000061a8:     	orr	x8, x9, #0x4
1000061ac:     	cmp	x8, x1
1000061b0:     	b.ls	0x1000061bc <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xac>
1000061b4:     	mov	x8, x9
1000061b8:     	b	0x1000061ec <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xdc>
1000061bc:     	lsl	x8, x9, #2
1000061c0:     	add	x10, x2, x8
1000061c4:     	add	x11, x0, x8
1000061c8:     	ldr	q4, [x11], #0x10
1000061cc:     	ldr	q5, [x10], #0x10
1000061d0:     	fsub.4s	v4, v4, v5
1000061d4:     	fmla.4s	v3, v4, v4
1000061d8:     	add	x8, x9, #0x4
1000061dc:     	add	x12, x9, #0x8
1000061e0:     	mov	x9, x8
1000061e4:     	cmp	x12, x1
1000061e8:     	b.ls	0x1000061c8 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xb8>
1000061ec:     	cmp	x1, x8
1000061f0:     	b.lo	0x100006268 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x158>
1000061f4:     	movi	d4, #0000000000000000
1000061f8:     	subs	x9, x1, x8
1000061fc:     	b.eq	0x100006224 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x114>
100006200:     	lsl	x10, x8, #2
100006204:     	add	x8, x0, x10
100006208:     	add	x10, x2, x10
10000620c:     	ldr	s5, [x8], #0x4
100006210:     	ldr	s6, [x10], #0x4
100006214:     	fsub	s5, s5, s6
100006218:     	fmadd	s4, s5, s5, s4
10000621c:     	subs	x9, x9, #0x1
100006220:     	b.ne	0x10000620c <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xfc>
100006224:     	fadd.4s	v2, v2, v3
100006228:     	fadd.4s	v0, v0, v1
10000622c:     	fadd.4s	v0, v0, v2
100006230:     	faddp.4s	v0, v0, v0
100006234:     	faddp.2s	s0, v0
100006238:     	fadd	s0, s4, s0
10000623c:     	ldp	x29, x30, [sp, #0x40]
100006240:     	add	sp, sp, #0x50
100006244:     	ret
100006248:     	str	xzr, [sp, #0x10]
10000624c:     	adrp	x4, 0x100050000 <dyld_stub_binder+0x100050000>
100006250:     	add	x4, x4, #0x4d0
100006254:     	mov	x1, sp
100006258:     	add	x2, sp, #0x8
10000625c:     	add	x3, sp, #0x10
100006260:     	mov	w0, #0x0                ; =0
100006264:     	bl	0x100040240 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
100006268:     	adrp	x3, 0x100050000 <dyld_stub_binder+0x100050000>
10000626c:     	add	x3, x3, #0x4e8
100006270:     	mov	x0, x8
100006274:     	mov	x2, x1
100006278:     	bl	0x10003ffc0 <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

