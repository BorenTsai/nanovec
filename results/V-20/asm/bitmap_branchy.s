0000000100006184 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE>:
100006184:     	sub	sp, sp, #0x70
100006188:     	stp	x22, x21, [sp, #0x40]
10000618c:     	stp	x20, x19, [sp, #0x50]
100006190:     	stp	x29, x30, [sp, #0x60]
100006194:     	add	x29, sp, #0x60
100006198:     	lsr	x8, x1, #6
10000619c:     	tst	x1, #0x3f
1000061a0:     	cinc	x8, x8, ne
1000061a4:     	stp	x3, x8, [sp]
1000061a8:     	cmp	x3, x8
1000061ac:     	b.ne	0x10000622c <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0xa8>
1000061b0:     	mov	x19, x3
1000061b4:     	mov	x20, x2
1000061b8:     	mov	x21, x1
1000061bc:     	mov	x22, x0
1000061c0:     	cbz	x3, 0x1000061d0 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x4c>
1000061c4:     	lsl	x1, x19, #3
1000061c8:     	mov	x0, x20
1000061cc:     	bl	0x1000516fc <dyld_stub_binder+0x1000516fc>
1000061d0:     	cbz	x21, 0x100006218 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x94>
1000061d4:     	mov	x8, #0x0                ; =0
1000061d8:     	mov	w9, #0x1                ; =1
1000061dc:     	b	0x1000061ec <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x68>
1000061e0:     	add	x8, x8, #0x1
1000061e4:     	cmp	x21, x8
1000061e8:     	b.eq	0x100006218 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x94>
1000061ec:     	ldrb	w10, [x22, x8]
1000061f0:     	cmp	w10, #0x3
1000061f4:     	b.ne	0x1000061e0 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x5c>
1000061f8:     	lsr	x0, x8, #6
1000061fc:     	cmp	x0, x19
100006200:     	b.hs	0x100006264 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0xe0>
100006204:     	lsl	x10, x9, x8
100006208:     	ldr	x11, [x20, x0, lsl #3]
10000620c:     	orr	x10, x11, x10
100006210:     	str	x10, [x20, x0, lsl #3]
100006214:     	b	0x1000061e0 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x5c>
100006218:     	ldp	x29, x30, [sp, #0x60]
10000621c:     	ldp	x20, x19, [sp, #0x50]
100006220:     	ldp	x22, x21, [sp, #0x40]
100006224:     	add	sp, sp, #0x70
100006228:     	ret
10000622c:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100006230:     	add	x8, x8, #0x2a0
100006234:     	mov	w9, #0x1                ; =1
100006238:     	stp	x8, x9, [sp, #0x10]
10000623c:     	mov	w8, #0x8                ; =8
100006240:     	stp	xzr, xzr, [sp, #0x28]
100006244:     	str	x8, [sp, #0x20]
100006248:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
10000624c:     	add	x4, x4, #0x2b0
100006250:     	mov	x1, sp
100006254:     	add	x2, sp, #0x8
100006258:     	add	x3, sp, #0x10
10000625c:     	mov	w0, #0x0                ; =0
100006260:     	bl	0x100051370 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
100006264:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100006268:     	add	x2, x2, #0x2c8
10000626c:     	mov	x1, x19
100006270:     	bl	0x1000513e8 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

0000000100006274 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E>:
100006274:     	sub	sp, sp, #0x80
100006278:     	stp	x24, x23, [sp, #0x40]
10000627c:     	stp	x22, x21, [sp, #0x50]
100006280:     	stp	x20, x19, [sp, #0x60]
100006284:     	stp	x29, x30, [sp, #0x70]
100006288:     	add	x29, sp, #0x70
10000628c:     	lsr	x8, x1, #6
100006290:     	tst	x1, #0x3f
100006294:     	cinc	x8, x8, ne
100006298:     	stp	x5, x8, [sp]
10000629c:     	cmp	x5, x8
1000062a0:     	b.ne	0x100006334 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xc0>
1000062a4:     	mov	x19, x5
1000062a8:     	mov	x20, x4
1000062ac:     	mov	x21, x3
1000062b0:     	mov	x22, x2
1000062b4:     	mov	x24, x1
1000062b8:     	mov	x23, x0
1000062bc:     	cbz	x5, 0x1000062cc <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x58>
1000062c0:     	lsl	x1, x19, #3
1000062c4:     	mov	x0, x20
1000062c8:     	bl	0x1000516fc <dyld_stub_binder+0x1000516fc>
1000062cc:     	cbz	x24, 0x10000631c <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xa8>
1000062d0:     	mov	x8, #0x0                ; =0
1000062d4:     	lsl	x9, x24, #2
1000062d8:     	mov	w10, #0x1               ; =1
1000062dc:     	b	0x1000062ec <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x78>
1000062e0:     	add	x8, x8, #0x1
1000062e4:     	subs	x9, x9, #0x4
1000062e8:     	b.eq	0x10000631c <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xa8>
1000062ec:     	ldr	w11, [x23, x8, lsl #2]
1000062f0:     	sub	w11, w11, w22
1000062f4:     	cmp	w11, w21
1000062f8:     	b.hs	0x1000062e0 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x6c>
1000062fc:     	lsr	x0, x8, #6
100006300:     	cmp	x0, x19
100006304:     	b.hs	0x10000636c <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xf8>
100006308:     	lsl	x11, x10, x8
10000630c:     	ldr	x12, [x20, x0, lsl #3]
100006310:     	orr	x11, x12, x11
100006314:     	str	x11, [x20, x0, lsl #3]
100006318:     	b	0x1000062e0 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x6c>
10000631c:     	ldp	x29, x30, [sp, #0x70]
100006320:     	ldp	x20, x19, [sp, #0x60]
100006324:     	ldp	x22, x21, [sp, #0x50]
100006328:     	ldp	x24, x23, [sp, #0x40]
10000632c:     	add	sp, sp, #0x80
100006330:     	ret
100006334:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100006338:     	add	x8, x8, #0x2a0
10000633c:     	mov	w9, #0x1                ; =1
100006340:     	stp	x8, x9, [sp, #0x10]
100006344:     	mov	w8, #0x8                ; =8
100006348:     	stp	xzr, xzr, [sp, #0x28]
10000634c:     	str	x8, [sp, #0x20]
100006350:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
100006354:     	add	x4, x4, #0x2b0
100006358:     	mov	x1, sp
10000635c:     	add	x2, sp, #0x8
100006360:     	add	x3, sp, #0x10
100006364:     	mov	w0, #0x0                ; =0
100006368:     	bl	0x100051370 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
10000636c:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100006370:     	add	x2, x2, #0x2c8
100006374:     	mov	x1, x19
100006378:     	bl	0x1000513e8 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

