000000010002415c <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE>:
10002415c:     	sub	sp, sp, #0x50
100024160:     	stp	x29, x30, [sp, #0x40]
100024164:     	add	x29, sp, #0x40
100024168:     	stp	x1, x3, [sp]
10002416c:     	cmp	x1, x3
100024170:     	b.ne	0x100024294 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x138>
100024174:     	cmp	x1, #0x10
100024178:     	b.hs	0x100024194 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x38>
10002417c:     	mov	x9, #0x0                ; =0
100024180:     	movi.2d	v0, #0000000000000000
100024184:     	movi.2d	v1, #0000000000000000
100024188:     	movi.2d	v2, #0000000000000000
10002418c:     	movi.2d	v3, #0000000000000000
100024190:     	b	0x1000241f4 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x98>
100024194:     	mov	x11, #0x0               ; =0
100024198:     	add	x8, x2, #0x20
10002419c:     	add	x10, x0, #0x20
1000241a0:     	movi.2d	v0, #0000000000000000
1000241a4:     	movi.2d	v1, #0000000000000000
1000241a8:     	movi.2d	v2, #0000000000000000
1000241ac:     	movi.2d	v3, #0000000000000000
1000241b0:     	ldp	q4, q5, [x10, #-0x20]
1000241b4:     	ldp	q6, q7, [x8, #-0x20]
1000241b8:     	fsub.4s	v4, v4, v6
1000241bc:     	fmla.4s	v3, v4, v4
1000241c0:     	fsub.4s	v4, v5, v7
1000241c4:     	fmla.4s	v2, v4, v4
1000241c8:     	ldp	q4, q5, [x10], #0x40
1000241cc:     	ldp	q6, q7, [x8], #0x40
1000241d0:     	fsub.4s	v4, v4, v6
1000241d4:     	fmla.4s	v1, v4, v4
1000241d8:     	fsub.4s	v4, v5, v7
1000241dc:     	add	x9, x11, #0x10
1000241e0:     	add	x12, x11, #0x20
1000241e4:     	fmla.4s	v0, v4, v4
1000241e8:     	mov	x11, x9
1000241ec:     	cmp	x12, x1
1000241f0:     	b.ls	0x1000241b0 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x54>
1000241f4:     	orr	x8, x9, #0x4
1000241f8:     	cmp	x8, x1
1000241fc:     	b.ls	0x100024208 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xac>
100024200:     	mov	x8, x9
100024204:     	b	0x100024238 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xdc>
100024208:     	lsl	x8, x9, #2
10002420c:     	add	x10, x2, x8
100024210:     	add	x11, x0, x8
100024214:     	ldr	q4, [x11], #0x10
100024218:     	ldr	q5, [x10], #0x10
10002421c:     	fsub.4s	v4, v4, v5
100024220:     	fmla.4s	v3, v4, v4
100024224:     	add	x8, x9, #0x4
100024228:     	add	x12, x9, #0x8
10002422c:     	mov	x9, x8
100024230:     	cmp	x12, x1
100024234:     	b.ls	0x100024214 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xb8>
100024238:     	cmp	x1, x8
10002423c:     	b.lo	0x1000242b4 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x158>
100024240:     	movi	d4, #0000000000000000
100024244:     	subs	x9, x1, x8
100024248:     	b.eq	0x100024270 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0x114>
10002424c:     	lsl	x10, x8, #2
100024250:     	add	x8, x0, x10
100024254:     	add	x10, x2, x10
100024258:     	ldr	s5, [x8], #0x4
10002425c:     	ldr	s6, [x10], #0x4
100024260:     	fsub	s5, s5, s6
100024264:     	fmadd	s4, s5, s5, s4
100024268:     	subs	x9, x9, #0x1
10002426c:     	b.ne	0x100024258 <__ZN7nanovec7kernels9l2sq_neon17hf0a73fec8bb2ab4fE+0xfc>
100024270:     	fadd.4s	v2, v2, v3
100024274:     	fadd.4s	v0, v0, v1
100024278:     	fadd.4s	v0, v0, v2
10002427c:     	faddp.4s	v0, v0, v0
100024280:     	faddp.2s	s0, v0
100024284:     	fadd	s0, s4, s0
100024288:     	ldp	x29, x30, [sp, #0x40]
10002428c:     	add	sp, sp, #0x50
100024290:     	ret
100024294:     	str	xzr, [sp, #0x10]
100024298:     	adrp	x4, 0x100075000 <_anon.a721097cacd560c7f8a10a40232d45f8.1+0x698>
10002429c:     	add	x4, x4, #0x808
1000242a0:     	mov	x1, sp
1000242a4:     	add	x2, sp, #0x8
1000242a8:     	add	x3, sp, #0x10
1000242ac:     	mov	w0, #0x0                ; =0
1000242b0:     	bl	0x10005ef64 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
1000242b4:     	adrp	x3, 0x100075000 <_anon.a721097cacd560c7f8a10a40232d45f8.1+0x698>
1000242b8:     	add	x3, x3, #0x820
1000242bc:     	mov	x0, x8
1000242c0:     	mov	x2, x1
1000242c4:     	bl	0x10005ece4 <__ZN4core5slice5index16slice_index_fail17h7c4bced4ab1ab8e2E>

