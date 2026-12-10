0000000100008cd0 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E>:
100008cd0:     	sub	sp, sp, #0x40
100008cd4:     	stp	x29, x30, [sp, #0x30]
100008cd8:     	add	x29, sp, #0x30
100008cdc:     	cmp	x3, x1
100008ce0:     	b.lo	0x100008d34 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x64>
100008ce4:     	cbz	x1, 0x100008d20 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x50>
100008ce8:     	mov	x9, #0x0                ; =0
100008cec:     	mov	x8, #0x0                ; =0
100008cf0:     	b	0x100008d00 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x30>
100008cf4:     	add	x9, x9, #0x1
100008cf8:     	cmp	x1, x9
100008cfc:     	b.eq	0x100008d24 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x54>
100008d00:     	ldrb	w10, [x0, x9]
100008d04:     	cmp	w10, #0x3
100008d08:     	b.ne	0x100008cf4 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x24>
100008d0c:     	cmp	x8, x3
100008d10:     	b.hs	0x100008d60 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x90>
100008d14:     	str	w9, [x2, x8, lsl #2]
100008d18:     	add	x8, x8, #0x1
100008d1c:     	b	0x100008cf4 <__ZN7nanovec6filter14select_branchy17h38d2e1ad064083a3E+0x24>
100008d20:     	mov	x8, #0x0                ; =0
100008d24:     	mov	x0, x8
100008d28:     	ldp	x29, x30, [sp, #0x30]
100008d2c:     	add	sp, sp, #0x40
100008d30:     	ret
100008d34:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100008d38:     	add	x8, x8, #0x1b0
100008d3c:     	mov	w9, #0x1                ; =1
100008d40:     	stp	x8, x9, [sp]
100008d44:     	mov	w8, #0x8                ; =8
100008d48:     	stp	xzr, xzr, [sp, #0x18]
100008d4c:     	str	x8, [sp, #0x10]
100008d50:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
100008d54:     	add	x1, x1, #0x1c0
100008d58:     	mov	x0, sp
100008d5c:     	bl	0x100051380 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
100008d60:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100008d64:     	add	x2, x2, #0x1d8
100008d68:     	mov	x0, x8
100008d6c:     	mov	x1, x3
100008d70:     	bl	0x100051188 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

0000000100008d74 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E>:
100008d74:     	sub	sp, sp, #0x40
100008d78:     	stp	x29, x30, [sp, #0x30]
100008d7c:     	add	x29, sp, #0x30
100008d80:     	cmp	x5, x1
100008d84:     	b.lo	0x100008de0 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x6c>
100008d88:     	cbz	x1, 0x100008dcc <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x58>
100008d8c:     	mov	x9, #0x0                ; =0
100008d90:     	mov	x8, #0x0                ; =0
100008d94:     	lsl	x10, x1, #2
100008d98:     	b	0x100008da8 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x34>
100008d9c:     	add	x9, x9, #0x1
100008da0:     	subs	x10, x10, #0x4
100008da4:     	b.eq	0x100008dd0 <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x5c>
100008da8:     	ldr	w11, [x0, x9, lsl #2]
100008dac:     	sub	w11, w11, w2
100008db0:     	cmp	w11, w3
100008db4:     	b.hs	0x100008d9c <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x28>
100008db8:     	cmp	x8, x5
100008dbc:     	b.hs	0x100008e0c <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x98>
100008dc0:     	str	w9, [x4, x8, lsl #2]
100008dc4:     	add	x8, x8, #0x1
100008dc8:     	b	0x100008d9c <__ZN7nanovec6filter14select_branchy17hb689b337da117759E+0x28>
100008dcc:     	mov	x8, #0x0                ; =0
100008dd0:     	mov	x0, x8
100008dd4:     	ldp	x29, x30, [sp, #0x30]
100008dd8:     	add	sp, sp, #0x40
100008ddc:     	ret
100008de0:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100008de4:     	add	x8, x8, #0x1b0
100008de8:     	mov	w9, #0x1                ; =1
100008dec:     	stp	x8, x9, [sp]
100008df0:     	mov	w8, #0x8                ; =8
100008df4:     	stp	xzr, xzr, [sp, #0x18]
100008df8:     	str	x8, [sp, #0x10]
100008dfc:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
100008e00:     	add	x1, x1, #0x1c0
100008e04:     	mov	x0, sp
100008e08:     	bl	0x100051380 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
100008e0c:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100008e10:     	add	x2, x2, #0x1d8
100008e14:     	mov	x0, x8
100008e18:     	mov	x1, x5
100008e1c:     	bl	0x100051188 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

