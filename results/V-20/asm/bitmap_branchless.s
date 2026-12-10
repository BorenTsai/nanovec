0000000100008e20 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E>:
100008e20:     	sub	sp, sp, #0xd0
100008e24:     	stp	d15, d14, [sp, #0x80]
100008e28:     	stp	d13, d12, [sp, #0x90]
100008e2c:     	stp	d11, d10, [sp, #0xa0]
100008e30:     	stp	d9, d8, [sp, #0xb0]
100008e34:     	stp	x29, x30, [sp, #0xc0]
100008e38:     	add	x29, sp, #0xc0
100008e3c:     	lsr	x8, x1, #6
100008e40:     	tst	x1, #0x3f
100008e44:     	cinc	x8, x8, ne
100008e48:     	stp	x5, x8, [sp, #0x40]
100008e4c:     	cmp	x5, x8
100008e50:     	b.ne	0x100009148 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x328>
100008e54:     	cbz	x1, 0x10000912c <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x30c>
100008e58:     	cbz	x5, 0x10000912c <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x30c>
100008e5c:     	mov	x10, #0x0               ; =0
100008e60:     	dup.4s	v0, w2
100008e64:     	dup.4s	v1, w3
100008e68:     	add	x8, x0, #0x20
100008e6c:     	mov	w9, #0x40               ; =64
100008e70:     	adrp	x11, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
100008e74:     	ldr	q22, [x11, #0xc50]
100008e78:     	mov	w11, #0x1               ; =1
100008e7c:     	dup.2d	v4, x11
100008e80:     	mov	w12, #0x3f              ; =63
100008e84:     	dup.2d	v6, x12
100008e88:     	mov	w13, #0x2               ; =2
100008e8c:     	dup.2d	v5, x13
100008e90:     	adrp	x13, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
100008e94:     	ldr	q2, [x13, #0xc40]
100008e98:     	stp	q2, q6, [sp]
100008e9c:     	mov	w13, #0x4               ; =4
100008ea0:     	dup.2d	v7, x13
100008ea4:     	mov	w13, #0x8               ; =8
100008ea8:     	dup.2d	v16, x13
100008eac:     	mov	w13, #0xc               ; =12
100008eb0:     	dup.2d	v17, x13
100008eb4:     	mov	w13, #0x10              ; =16
100008eb8:     	dup.2d	v18, x13
100008ebc:     	mov	x13, x1
100008ec0:     	stp	q4, q22, [sp, #0x20]
100008ec4:     	b	0x100008ee4 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xc4>
100008ec8:     	mov	x17, #0x0               ; =0
100008ecc:     	str	x17, [x4, x10, lsl #3]
100008ed0:     	add	x10, x10, #0x1
100008ed4:     	add	x8, x8, #0x100
100008ed8:     	add	x0, x0, #0x100
100008edc:     	cmp	x10, x5
100008ee0:     	b.eq	0x10000912c <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x30c>
100008ee4:     	mov	x14, x13
100008ee8:     	subs	x13, x13, #0x40
100008eec:     	csel	x14, x14, x9, lo
100008ef0:     	lsl	x16, x10, #6
100008ef4:     	subs	x15, x1, x16
100008ef8:     	cmp	x15, #0x40
100008efc:     	csel	x15, x15, x9, lo
100008f00:     	subs	x16, x1, x16
100008f04:     	b.eq	0x100008ec8 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xa8>
100008f08:     	cmp	x16, #0x2
100008f0c:     	b.hs	0x100008f1c <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xfc>
100008f10:     	mov	x16, #0x0               ; =0
100008f14:     	mov	x17, #0x0               ; =0
100008f18:     	b	0x100009104 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2e4>
100008f1c:     	cmp	x16, #0x10
100008f20:     	b.hs	0x100008f30 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x110>
100008f24:     	mov	x16, #0x0               ; =0
100008f28:     	mov	x17, #0x0               ; =0
100008f2c:     	b	0x1000090a4 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x284>
100008f30:     	movi.2d	v19, #0000000000000000
100008f34:     	and	x17, x14, #0x70
100008f38:     	movi.2d	v20, #0000000000000000
100008f3c:     	and	x16, x15, #0x70
100008f40:     	mov	x6, x8
100008f44:     	ldr	q27, [sp]
100008f48:     	movi.2d	v23, #0000000000000000
100008f4c:     	movi.2d	v24, #0000000000000000
100008f50:     	movi.2d	v21, #0000000000000000
100008f54:     	movi.2d	v28, #0000000000000000
100008f58:     	movi.2d	v25, #0000000000000000
100008f5c:     	movi.2d	v26, #0000000000000000
100008f60:     	add.2d	v29, v22, v7
100008f64:     	add.2d	v30, v27, v7
100008f68:     	add.2d	v31, v22, v16
100008f6c:     	add.2d	v8, v27, v16
100008f70:     	add.2d	v9, v22, v17
100008f74:     	ldp	q10, q11, [x6, #-0x20]
100008f78:     	sub.4s	v10, v10, v0
100008f7c:     	ldp	q12, q13, [x6], #0x40
100008f80:     	sub.4s	v11, v11, v0
100008f84:     	sub.4s	v12, v12, v0
100008f88:     	sub.4s	v13, v13, v0
100008f8c:     	cmhi.4s	v10, v1, v10
100008f90:     	ushll2.2d	v14, v10, #0x0
100008f94:     	dup.2d	v15, x11
100008f98:     	and.16b	v14, v14, v15
100008f9c:     	ushll.2d	v10, v10, #0x0
100008fa0:     	and.16b	v10, v10, v15
100008fa4:     	cmhi.4s	v11, v1, v11
100008fa8:     	ushll2.2d	v6, v11, #0x0
100008fac:     	and.16b	v6, v6, v15
100008fb0:     	ushll.2d	v11, v11, #0x0
100008fb4:     	and.16b	v11, v11, v15
100008fb8:     	cmhi.4s	v12, v1, v12
100008fbc:     	ushll2.2d	v2, v12, #0x0
100008fc0:     	and.16b	v2, v2, v15
100008fc4:     	ushll.2d	v12, v12, #0x0
100008fc8:     	and.16b	v12, v12, v15
100008fcc:     	cmhi.4s	v13, v1, v13
100008fd0:     	ushll2.2d	v3, v13, #0x0
100008fd4:     	and.16b	v3, v3, v15
100008fd8:     	ushll.2d	v13, v13, #0x0
100008fdc:     	dup.2d	v4, x12
100008fe0:     	and.16b	v13, v13, v15
100008fe4:     	and.16b	v15, v22, v4
100008fe8:     	ushl.2d	v10, v10, v15
100008fec:     	add.2d	v15, v27, v17
100008ff0:     	and.16b	v30, v30, v4
100008ff4:     	and.16b	v29, v29, v4
100008ff8:     	and.16b	v8, v8, v4
100008ffc:     	and.16b	v31, v31, v4
100009000:     	and.16b	v15, v15, v4
100009004:     	and.16b	v9, v9, v4
100009008:     	and.16b	v4, v27, v4
10000900c:     	ushl.2d	v4, v14, v4
100009010:     	ushl.2d	v29, v11, v29
100009014:     	ushl.2d	v6, v6, v30
100009018:     	ushl.2d	v30, v12, v31
10000901c:     	ushl.2d	v2, v2, v8
100009020:     	ushl.2d	v31, v13, v9
100009024:     	ushl.2d	v3, v3, v15
100009028:     	orr.16b	v20, v4, v20
10000902c:     	orr.16b	v19, v10, v19
100009030:     	orr.16b	v24, v6, v24
100009034:     	orr.16b	v23, v29, v23
100009038:     	orr.16b	v28, v2, v28
10000903c:     	orr.16b	v21, v30, v21
100009040:     	orr.16b	v26, v3, v26
100009044:     	orr.16b	v25, v31, v25
100009048:     	add.2d	v27, v27, v18
10000904c:     	add.2d	v22, v22, v18
100009050:     	subs	x17, x17, #0x10
100009054:     	b.ne	0x100008f60 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x140>
100009058:     	orr.16b	v2, v23, v19
10000905c:     	orr.16b	v3, v24, v20
100009060:     	orr.16b	v3, v28, v3
100009064:     	orr.16b	v2, v21, v2
100009068:     	orr.16b	v2, v25, v2
10000906c:     	orr.16b	v3, v26, v3
100009070:     	orr.16b	v2, v2, v3
100009074:     	ext.16b	v3, v2, v2, #0x8
100009078:     	orr.8b	v2, v2, v3
10000907c:     	fmov	x17, d2
100009080:     	cmp	x15, x16
100009084:     	b.ne	0x100009094 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x274>
100009088:     	ldp	q4, q22, [sp, #0x20]
10000908c:     	ldr	q6, [sp, #0x10]
100009090:     	b	0x100008ecc <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xac>
100009094:     	tst	x15, #0xe
100009098:     	ldp	q4, q22, [sp, #0x20]
10000909c:     	ldr	q6, [sp, #0x10]
1000090a0:     	b.eq	0x100009104 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2e4>
1000090a4:     	and	x6, x14, #0x7e
1000090a8:     	dup.2d	v2, x16
1000090ac:     	sub	x6, x16, x6
1000090b0:     	add	x7, x0, x16, lsl #2
1000090b4:     	and	x16, x15, #0x7e
1000090b8:     	movi.2d	v19, #0000000000000000
1000090bc:     	mov.d	v19[0], x17
1000090c0:     	orr.16b	v20, v2, v22
1000090c4:     	ldr	d2, [x7], #0x8
1000090c8:     	sub.2s	v2, v2, v0
1000090cc:     	cmhi.2s	v2, v1, v2
1000090d0:     	ushll.2d	v2, v2, #0x0
1000090d4:     	and.16b	v2, v2, v4
1000090d8:     	and.16b	v3, v20, v6
1000090dc:     	ushl.2d	v2, v2, v3
1000090e0:     	orr.16b	v19, v2, v19
1000090e4:     	add.2d	v20, v20, v5
1000090e8:     	adds	x6, x6, #0x2
1000090ec:     	b.ne	0x1000090c4 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2a4>
1000090f0:     	ext.16b	v2, v19, v19, #0x8
1000090f4:     	orr.8b	v2, v19, v2
1000090f8:     	fmov	x17, d2
1000090fc:     	cmp	x15, x16
100009100:     	b.eq	0x100008ecc <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xac>
100009104:     	ldr	w15, [x0, x16, lsl #2]
100009108:     	sub	w15, w15, w2
10000910c:     	cmp	w15, w3
100009110:     	cset	w15, lo
100009114:     	lsl	x15, x15, x16
100009118:     	orr	x17, x15, x17
10000911c:     	add	x16, x16, #0x1
100009120:     	cmp	x14, x16
100009124:     	b.ne	0x100009104 <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0x2e4>
100009128:     	b	0x100008ecc <__ZN7nanovec6filter17bitmap_branchless17hd4bbba760914ae41E+0xac>
10000912c:     	ldp	x29, x30, [sp, #0xc0]
100009130:     	ldp	d9, d8, [sp, #0xb0]
100009134:     	ldp	d11, d10, [sp, #0xa0]
100009138:     	ldp	d13, d12, [sp, #0x90]
10000913c:     	ldp	d15, d14, [sp, #0x80]
100009140:     	add	sp, sp, #0xd0
100009144:     	ret
100009148:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
10000914c:     	add	x8, x8, #0x170
100009150:     	mov	w9, #0x1                ; =1
100009154:     	stp	x8, x9, [sp, #0x50]
100009158:     	mov	w8, #0x8                ; =8
10000915c:     	stp	xzr, xzr, [sp, #0x68]
100009160:     	str	x8, [sp, #0x60]
100009164:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
100009168:     	add	x4, x4, #0x1f0
10000916c:     	add	x1, sp, #0x40
100009170:     	add	x2, sp, #0x48
100009174:     	add	x3, sp, #0x50
100009178:     	mov	w0, #0x0                ; =0
10000917c:     	bl	0x100051110 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

0000000100009180 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE>:
100009180:     	sub	sp, sp, #0x110
100009184:     	stp	d15, d14, [sp, #0xb0]
100009188:     	stp	d13, d12, [sp, #0xc0]
10000918c:     	stp	d11, d10, [sp, #0xd0]
100009190:     	stp	d9, d8, [sp, #0xe0]
100009194:     	stp	x28, x27, [sp, #0xf0]
100009198:     	stp	x29, x30, [sp, #0x100]
10000919c:     	add	x29, sp, #0x100
1000091a0:     	lsr	x8, x1, #6
1000091a4:     	tst	x1, #0x3f
1000091a8:     	cinc	x8, x8, ne
1000091ac:     	stp	x3, x8, [sp, #0x70]
1000091b0:     	cmp	x3, x8
1000091b4:     	b.ne	0x100009500 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x380>
1000091b8:     	cbz	x1, 0x1000094e0 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x360>
1000091bc:     	cbz	x3, 0x1000094e0 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x360>
1000091c0:     	mov	x9, #0x0                ; =0
1000091c4:     	mov	w8, #0x40               ; =64
1000091c8:     	adrp	x10, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
1000091cc:     	ldr	q26, [x10, #0xc40]
1000091d0:     	adrp	x10, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
1000091d4:     	ldr	q1, [x10, #0xc50]
1000091d8:     	movi.4h	v2, #0x3
1000091dc:     	mov	w10, #0x1               ; =1
1000091e0:     	dup.2d	v3, x10
1000091e4:     	mov	w11, #0x4               ; =4
1000091e8:     	dup.2d	v4, x11
1000091ec:     	mov	w11, #0x3f              ; =63
1000091f0:     	adrp	x12, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
1000091f4:     	ldr	q0, [x12, #0xc60]
1000091f8:     	str	q0, [sp, #0x50]
1000091fc:     	adrp	x12, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
100009200:     	ldr	q0, [x12, #0xc70]
100009204:     	str	q0, [sp, #0x40]
100009208:     	adrp	x12, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
10000920c:     	ldr	q0, [x12, #0xc80]
100009210:     	str	q0, [sp, #0x30]
100009214:     	adrp	x12, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
100009218:     	ldr	q0, [x12, #0xc90]
10000921c:     	str	q0, [sp, #0x20]
100009220:     	adrp	x12, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
100009224:     	ldr	q0, [x12, #0xca0]
100009228:     	str	q0, [sp, #0x10]
10000922c:     	adrp	x12, 0x100054000 <_anon.df1b0697a41a6eb7697de00c7049db63.2+0x2ae>
100009230:     	ldr	q0, [x12, #0xcb0]
100009234:     	str	q0, [sp]
100009238:     	movi.16b	v19, #0x3
10000923c:     	mov	w12, #0x10              ; =16
100009240:     	mov	x13, x1
100009244:     	dup.2d	v20, x11
100009248:     	str	q1, [sp, #0x60]
10000924c:     	b	0x100009268 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xe8>
100009250:     	mov	x17, #0x0               ; =0
100009254:     	str	x17, [x2, x9, lsl #3]
100009258:     	add	x9, x9, #0x1
10000925c:     	add	x0, x0, #0x40
100009260:     	cmp	x9, x3
100009264:     	b.eq	0x1000094e0 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x360>
100009268:     	mov	x14, x13
10000926c:     	subs	x13, x13, #0x40
100009270:     	csel	x14, x14, x8, lo
100009274:     	lsl	x15, x9, #6
100009278:     	subs	x16, x1, x15
10000927c:     	cmp	x16, #0x40
100009280:     	csel	x16, x16, x8, lo
100009284:     	subs	x15, x1, x15
100009288:     	b.eq	0x100009250 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd0>
10000928c:     	cmp	x15, #0x4
100009290:     	b.hs	0x1000092a0 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x120>
100009294:     	mov	x15, #0x0               ; =0
100009298:     	mov	x17, #0x0               ; =0
10000929c:     	b	0x1000094bc <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x33c>
1000092a0:     	cmp	x15, #0x10
1000092a4:     	b.hs	0x1000092b4 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x134>
1000092a8:     	mov	x15, #0x0               ; =0
1000092ac:     	mov	x17, #0x0               ; =0
1000092b0:     	b	0x100009434 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x2b4>
1000092b4:     	and	x17, x14, #0x70
1000092b8:     	and	x15, x16, #0x70
1000092bc:     	movi.2d	v21, #0000000000000000
1000092c0:     	mov	x4, x0
1000092c4:     	mov.16b	v22, v1
1000092c8:     	movi.2d	v23, #0000000000000000
1000092cc:     	mov.16b	v1, v26
1000092d0:     	ldp	q27, q28, [sp]
1000092d4:     	movi.2d	v24, #0000000000000000
1000092d8:     	ldp	q29, q31, [sp, #0x20]
1000092dc:     	movi.2d	v25, #0000000000000000
1000092e0:     	ldp	q10, q12, [sp, #0x40]
1000092e4:     	movi.2d	v8, #0000000000000000
1000092e8:     	movi.2d	v30, #0000000000000000
1000092ec:     	movi.2d	v11, #0000000000000000
1000092f0:     	movi.2d	v9, #0000000000000000
1000092f4:     	ldr	q13, [x4], #0x10
1000092f8:     	cmeq.16b	v13, v13, v19
1000092fc:     	ushll2.8h	v14, v13, #0x0
100009300:     	ushll2.4s	v15, v14, #0x0
100009304:     	ushll.2d	v5, v15, #0x0
100009308:     	dup.2d	v6, x10
10000930c:     	and.16b	v5, v5, v6
100009310:     	ushll.4s	v14, v14, #0x0
100009314:     	ushll2.2d	v7, v14, #0x0
100009318:     	and.16b	v7, v7, v6
10000931c:     	ushll.8h	v13, v13, #0x0
100009320:     	ushll2.4s	v16, v13, #0x0
100009324:     	ushll2.2d	v17, v16, #0x0
100009328:     	and.16b	v17, v17, v6
10000932c:     	ushll2.2d	v15, v15, #0x0
100009330:     	and.16b	v15, v15, v6
100009334:     	ushll.2d	v14, v14, #0x0
100009338:     	and.16b	v14, v14, v6
10000933c:     	ushll.2d	v16, v16, #0x0
100009340:     	and.16b	v16, v16, v6
100009344:     	ushll.4s	v13, v13, #0x0
100009348:     	ushll2.2d	v18, v13, #0x0
10000934c:     	and.16b	v18, v18, v6
100009350:     	ushll.2d	v13, v13, #0x0
100009354:     	dup.2d	v0, x11
100009358:     	and.16b	v6, v13, v6
10000935c:     	and.16b	v13, v22, v0
100009360:     	ushl.2d	v6, v6, v13
100009364:     	and.16b	v13, v26, v0
100009368:     	ushl.2d	v18, v18, v13
10000936c:     	and.16b	v13, v27, v0
100009370:     	ushl.2d	v16, v16, v13
100009374:     	and.16b	v13, v29, v0
100009378:     	ushl.2d	v13, v14, v13
10000937c:     	and.16b	v14, v12, v0
100009380:     	ushl.2d	v14, v15, v14
100009384:     	and.16b	v15, v28, v0
100009388:     	ushl.2d	v17, v17, v15
10000938c:     	and.16b	v15, v31, v0
100009390:     	ushl.2d	v7, v7, v15
100009394:     	and.16b	v0, v10, v0
100009398:     	ushl.2d	v0, v5, v0
10000939c:     	orr.16b	v11, v0, v11
1000093a0:     	orr.16b	v30, v7, v30
1000093a4:     	orr.16b	v25, v17, v25
1000093a8:     	orr.16b	v9, v14, v9
1000093ac:     	orr.16b	v8, v13, v8
1000093b0:     	orr.16b	v24, v16, v24
1000093b4:     	orr.16b	v23, v18, v23
1000093b8:     	orr.16b	v21, v6, v21
1000093bc:     	dup.2d	v0, x12
1000093c0:     	add.2d	v27, v27, v0
1000093c4:     	add.2d	v26, v26, v0
1000093c8:     	add.2d	v22, v22, v0
1000093cc:     	add.2d	v28, v28, v0
1000093d0:     	add.2d	v29, v29, v0
1000093d4:     	add.2d	v31, v31, v0
1000093d8:     	add.2d	v10, v10, v0
1000093dc:     	add.2d	v12, v12, v0
1000093e0:     	subs	x17, x17, #0x10
1000093e4:     	b.ne	0x1000092f4 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x174>
1000093e8:     	orr.16b	v0, v21, v8
1000093ec:     	orr.16b	v5, v24, v11
1000093f0:     	orr.16b	v0, v0, v5
1000093f4:     	orr.16b	v5, v23, v30
1000093f8:     	orr.16b	v6, v25, v9
1000093fc:     	orr.16b	v5, v5, v6
100009400:     	orr.16b	v0, v0, v5
100009404:     	ext.16b	v5, v0, v0, #0x8
100009408:     	orr.8b	v0, v0, v5
10000940c:     	fmov	x17, d0
100009410:     	cmp	x16, x15
100009414:     	b.ne	0x100009424 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x2a4>
100009418:     	mov.16b	v26, v1
10000941c:     	ldr	q1, [sp, #0x60]
100009420:     	b	0x100009254 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd4>
100009424:     	tst	x16, #0xc
100009428:     	mov.16b	v26, v1
10000942c:     	ldr	q1, [sp, #0x60]
100009430:     	b.eq	0x1000094bc <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x33c>
100009434:     	mov	x4, x15
100009438:     	and	x5, x14, #0x7c
10000943c:     	and	x15, x16, #0x7c
100009440:     	movi.2d	v21, #0000000000000000
100009444:     	movi.2d	v22, #0000000000000000
100009448:     	mov.d	v22[0], x17
10000944c:     	dup.2d	v0, x4
100009450:     	orr.16b	v23, v0, v26
100009454:     	orr.16b	v24, v0, v1
100009458:     	ldr	s0, [x0, x4]
10000945c:     	ushll.8h	v0, v0, #0x0
100009460:     	cmeq.4h	v0, v0, v2
100009464:     	ushll.4s	v0, v0, #0x0
100009468:     	ushll2.2d	v5, v0, #0x0
10000946c:     	and.16b	v5, v5, v3
100009470:     	ushll.2d	v0, v0, #0x0
100009474:     	and.16b	v0, v0, v3
100009478:     	and.16b	v6, v23, v20
10000947c:     	and.16b	v7, v24, v20
100009480:     	ushl.2d	v0, v0, v7
100009484:     	ushl.2d	v5, v5, v6
100009488:     	orr.16b	v21, v5, v21
10000948c:     	orr.16b	v22, v0, v22
100009490:     	add	x4, x4, #0x4
100009494:     	add.2d	v23, v23, v4
100009498:     	add.2d	v24, v24, v4
10000949c:     	cmp	x5, x4
1000094a0:     	b.ne	0x100009458 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x2d8>
1000094a4:     	orr.16b	v0, v22, v21
1000094a8:     	ext.16b	v5, v0, v0, #0x8
1000094ac:     	orr.8b	v0, v0, v5
1000094b0:     	fmov	x17, d0
1000094b4:     	cmp	x16, x15
1000094b8:     	b.eq	0x100009254 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd4>
1000094bc:     	ldrb	w16, [x0, x15]
1000094c0:     	cmp	w16, #0x3
1000094c4:     	cset	w16, eq
1000094c8:     	lsl	x16, x16, x15
1000094cc:     	orr	x17, x16, x17
1000094d0:     	add	x15, x15, #0x1
1000094d4:     	cmp	x14, x15
1000094d8:     	b.ne	0x1000094bc <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0x33c>
1000094dc:     	b	0x100009254 <__ZN7nanovec6filter17bitmap_branchless17he7f3e6dfd5632c9cE+0xd4>
1000094e0:     	ldp	x29, x30, [sp, #0x100]
1000094e4:     	ldp	x28, x27, [sp, #0xf0]
1000094e8:     	ldp	d9, d8, [sp, #0xe0]
1000094ec:     	ldp	d11, d10, [sp, #0xd0]
1000094f0:     	ldp	d13, d12, [sp, #0xc0]
1000094f4:     	ldp	d15, d14, [sp, #0xb0]
1000094f8:     	add	sp, sp, #0x110
1000094fc:     	ret
100009500:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100009504:     	add	x8, x8, #0x170
100009508:     	mov	w9, #0x1                ; =1
10000950c:     	stp	x8, x9, [sp, #0x80]
100009510:     	mov	w8, #0x8                ; =8
100009514:     	stp	xzr, xzr, [sp, #0x98]
100009518:     	str	x8, [sp, #0x90]
10000951c:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
100009520:     	add	x4, x4, #0x1f0
100009524:     	add	x1, sp, #0x70
100009528:     	add	x2, sp, #0x78
10000952c:     	add	x3, sp, #0x80
100009530:     	mov	w0, #0x0                ; =0
100009534:     	bl	0x100051110 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

