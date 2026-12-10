0000000100008ad8 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE>:
100008ad8:     	sub	sp, sp, #0x70
100008adc:     	stp	x22, x21, [sp, #0x40]
100008ae0:     	stp	x20, x19, [sp, #0x50]
100008ae4:     	stp	x29, x30, [sp, #0x60]
100008ae8:     	add	x29, sp, #0x60
100008aec:     	lsr	x8, x1, #6
100008af0:     	tst	x1, #0x3f
100008af4:     	cinc	x8, x8, ne
100008af8:     	stp	x3, x8, [sp]
100008afc:     	cmp	x3, x8
100008b00:     	b.ne	0x100008b80 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0xa8>
100008b04:     	mov	x19, x3
100008b08:     	mov	x20, x2
100008b0c:     	mov	x21, x1
100008b10:     	mov	x22, x0
100008b14:     	cbz	x3, 0x100008b24 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x4c>
100008b18:     	lsl	x1, x19, #3
100008b1c:     	mov	x0, x20
100008b20:     	bl	0x10005149c <dyld_stub_binder+0x10005149c>
100008b24:     	cbz	x21, 0x100008b6c <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x94>
100008b28:     	mov	x8, #0x0                ; =0
100008b2c:     	mov	w9, #0x1                ; =1
100008b30:     	b	0x100008b40 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x68>
100008b34:     	add	x8, x8, #0x1
100008b38:     	cmp	x21, x8
100008b3c:     	b.eq	0x100008b6c <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x94>
100008b40:     	ldrb	w10, [x22, x8]
100008b44:     	cmp	w10, #0x3
100008b48:     	b.ne	0x100008b34 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x5c>
100008b4c:     	lsr	x0, x8, #6
100008b50:     	cmp	x0, x19
100008b54:     	b.hs	0x100008bb8 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0xe0>
100008b58:     	lsl	x10, x9, x8
100008b5c:     	ldr	x11, [x20, x0, lsl #3]
100008b60:     	orr	x10, x11, x10
100008b64:     	str	x10, [x20, x0, lsl #3]
100008b68:     	b	0x100008b34 <__ZN7nanovec6filter14bitmap_branchy17h9af8c5d2e9d676ecE+0x5c>
100008b6c:     	ldp	x29, x30, [sp, #0x60]
100008b70:     	ldp	x20, x19, [sp, #0x50]
100008b74:     	ldp	x22, x21, [sp, #0x40]
100008b78:     	add	sp, sp, #0x70
100008b7c:     	ret
100008b80:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100008b84:     	add	x8, x8, #0x170
100008b88:     	mov	w9, #0x1                ; =1
100008b8c:     	stp	x8, x9, [sp, #0x10]
100008b90:     	mov	w8, #0x8                ; =8
100008b94:     	stp	xzr, xzr, [sp, #0x28]
100008b98:     	str	x8, [sp, #0x20]
100008b9c:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
100008ba0:     	add	x4, x4, #0x180
100008ba4:     	mov	x1, sp
100008ba8:     	add	x2, sp, #0x8
100008bac:     	add	x3, sp, #0x10
100008bb0:     	mov	w0, #0x0                ; =0
100008bb4:     	bl	0x100051110 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
100008bb8:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100008bbc:     	add	x2, x2, #0x198
100008bc0:     	mov	x1, x19
100008bc4:     	bl	0x100051188 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

0000000100008bc8 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E>:
100008bc8:     	sub	sp, sp, #0x80
100008bcc:     	stp	x24, x23, [sp, #0x40]
100008bd0:     	stp	x22, x21, [sp, #0x50]
100008bd4:     	stp	x20, x19, [sp, #0x60]
100008bd8:     	stp	x29, x30, [sp, #0x70]
100008bdc:     	add	x29, sp, #0x70
100008be0:     	lsr	x8, x1, #6
100008be4:     	tst	x1, #0x3f
100008be8:     	cinc	x8, x8, ne
100008bec:     	stp	x5, x8, [sp]
100008bf0:     	cmp	x5, x8
100008bf4:     	b.ne	0x100008c88 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xc0>
100008bf8:     	mov	x19, x5
100008bfc:     	mov	x20, x4
100008c00:     	mov	x21, x3
100008c04:     	mov	x22, x2
100008c08:     	mov	x24, x1
100008c0c:     	mov	x23, x0
100008c10:     	cbz	x5, 0x100008c20 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x58>
100008c14:     	lsl	x1, x19, #3
100008c18:     	mov	x0, x20
100008c1c:     	bl	0x10005149c <dyld_stub_binder+0x10005149c>
100008c20:     	cbz	x24, 0x100008c70 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xa8>
100008c24:     	mov	x8, #0x0                ; =0
100008c28:     	lsl	x9, x24, #2
100008c2c:     	mov	w10, #0x1               ; =1
100008c30:     	b	0x100008c40 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x78>
100008c34:     	add	x8, x8, #0x1
100008c38:     	subs	x9, x9, #0x4
100008c3c:     	b.eq	0x100008c70 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xa8>
100008c40:     	ldr	w11, [x23, x8, lsl #2]
100008c44:     	sub	w11, w11, w22
100008c48:     	cmp	w11, w21
100008c4c:     	b.hs	0x100008c34 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x6c>
100008c50:     	lsr	x0, x8, #6
100008c54:     	cmp	x0, x19
100008c58:     	b.hs	0x100008cc0 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0xf8>
100008c5c:     	lsl	x11, x10, x8
100008c60:     	ldr	x12, [x20, x0, lsl #3]
100008c64:     	orr	x11, x12, x11
100008c68:     	str	x11, [x20, x0, lsl #3]
100008c6c:     	b	0x100008c34 <__ZN7nanovec6filter14bitmap_branchy17hcbbc25ec50315667E+0x6c>
100008c70:     	ldp	x29, x30, [sp, #0x70]
100008c74:     	ldp	x20, x19, [sp, #0x60]
100008c78:     	ldp	x22, x21, [sp, #0x50]
100008c7c:     	ldp	x24, x23, [sp, #0x40]
100008c80:     	add	sp, sp, #0x80
100008c84:     	ret
100008c88:     	adrp	x8, 0x100064000 <dyld_stub_binder+0x100064000>
100008c8c:     	add	x8, x8, #0x170
100008c90:     	mov	w9, #0x1                ; =1
100008c94:     	stp	x8, x9, [sp, #0x10]
100008c98:     	mov	w8, #0x8                ; =8
100008c9c:     	stp	xzr, xzr, [sp, #0x28]
100008ca0:     	str	x8, [sp, #0x20]
100008ca4:     	adrp	x4, 0x100064000 <dyld_stub_binder+0x100064000>
100008ca8:     	add	x4, x4, #0x180
100008cac:     	mov	x1, sp
100008cb0:     	add	x2, sp, #0x8
100008cb4:     	add	x3, sp, #0x10
100008cb8:     	mov	w0, #0x0                ; =0
100008cbc:     	bl	0x100051110 <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>
100008cc0:     	adrp	x2, 0x100064000 <dyld_stub_binder+0x100064000>
100008cc4:     	add	x2, x2, #0x198
100008cc8:     	mov	x1, x19
100008ccc:     	bl	0x100051188 <__ZN4core9panicking18panic_bounds_check17h4b8f89ffa5f7d992E>

