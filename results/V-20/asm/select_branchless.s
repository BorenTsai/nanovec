0000000100006be4 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E>:
100006be4:     	sub	sp, sp, #0x40
100006be8:     	stp	x29, x30, [sp, #0x30]
100006bec:     	add	x29, sp, #0x30
100006bf0:     	cmp	x3, x1
100006bf4:     	b.lo	0x100006c40 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x5c>
100006bf8:     	cbz	x1, 0x100006c2c <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x48>
100006bfc:     	mov	x9, #0x0                ; =0
100006c00:     	mov	x8, #0x0                ; =0
100006c04:     	cmp	x8, x3
100006c08:     	b.hs	0x100006c6c <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x88>
100006c0c:     	ldrb	w10, [x0, x9]
100006c10:     	str	w9, [x2, x8, lsl #2]
100006c14:     	cmp	w10, #0x3
100006c18:     	cinc	x8, x8, eq
100006c1c:     	add	x9, x9, #0x1
100006c20:     	cmp	x1, x9
100006c24:     	b.ne	0x100006c04 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x20>
100006c28:     	b	0x100006c30 <__ZN7nanovec6filter17select_branchless17h56cfba1dd4b707f1E+0x4c>
100006c2c:     	mov	x8, #0x0                ; =0
100006c30:     	mov	x0, x8
100006c34:     	ldp	x29, x30, [sp, #0x30]
100006c38:     	add	sp, sp, #0x40
100006c3c:     	ret
100006c40:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100006c44:     	add	x8, x8, #0x2e0
100006c48:     	mov	w9, #0x1                ; =1
100006c4c:     	stp	x8, x9, [sp]
100006c50:     	mov	w8, #0x8                ; =8
100006c54:     	stp	xzr, xzr, [sp, #0x18]
100006c58:     	str	x8, [sp, #0x10]
100006c5c:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
100006c60:     	add	x1, x1, #0x338
100006c64:     	mov	x0, sp
100006c68:     	bl	0x1000515e0 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
100006c6c:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100006c70:     	add	x2, x2, #0x350
100006c74:     	mov	x0, x8
100006c78:     	mov	x1, x3
100006c7c:     	bl	0x1000513e8 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

0000000100006c80 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E>:
100006c80:     	sub	sp, sp, #0x40
100006c84:     	stp	x29, x30, [sp, #0x30]
100006c88:     	add	x29, sp, #0x30
100006c8c:     	cmp	x5, x1
100006c90:     	b.lo	0x100006ce4 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x64>
100006c94:     	cbz	x1, 0x100006cd0 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x50>
100006c98:     	mov	x9, #0x0                ; =0
100006c9c:     	mov	x8, #0x0                ; =0
100006ca0:     	lsl	x10, x1, #2
100006ca4:     	cmp	x8, x5
100006ca8:     	b.hs	0x100006d10 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x90>
100006cac:     	ldr	w11, [x0, x9, lsl #2]
100006cb0:     	str	w9, [x4, x8, lsl #2]
100006cb4:     	sub	w11, w11, w2
100006cb8:     	cmp	w11, w3
100006cbc:     	cinc	x8, x8, lo
100006cc0:     	add	x9, x9, #0x1
100006cc4:     	subs	x10, x10, #0x4
100006cc8:     	b.ne	0x100006ca4 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x24>
100006ccc:     	b	0x100006cd4 <__ZN7nanovec6filter17select_branchless17hd08543b7d2c49305E+0x54>
100006cd0:     	mov	x8, #0x0                ; =0
100006cd4:     	mov	x0, x8
100006cd8:     	ldp	x29, x30, [sp, #0x30]
100006cdc:     	add	sp, sp, #0x40
100006ce0:     	ret
100006ce4:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100006ce8:     	add	x8, x8, #0x2e0
100006cec:     	mov	w9, #0x1                ; =1
100006cf0:     	stp	x8, x9, [sp]
100006cf4:     	mov	w8, #0x8                ; =8
100006cf8:     	stp	xzr, xzr, [sp, #0x18]
100006cfc:     	str	x8, [sp, #0x10]
100006d00:     	adrp	x1, 0x100064000 <dyld_stub_binder+0x100064000>
100006d04:     	add	x1, x1, #0x338
100006d08:     	mov	x0, sp
100006d0c:     	bl	0x1000515e0 <__ZN4core9panicking9panic_fmt17h9ec18d20141b7425E>
100006d10:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100006d14:     	add	x2, x2, #0x350
100006d18:     	mov	x0, x8
100006d1c:     	mov	x1, x5
100006d20:     	bl	0x1000513e8 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

