00000001000021cc <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E>:
1000021cc:     	sub	sp, sp, #0x50
1000021d0:     	stp	x29, x30, [sp, #0x40]
1000021d4:     	add	x29, sp, #0x40
1000021d8:     	stp	x1, x3, [sp]
1000021dc:     	cmp	x1, x3
1000021e0:     	b.ne	0x100002210 <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E+0x44>
1000021e4:     	movi	d0, #0000000000000000
1000021e8:     	cbz	x1, 0x100002204 <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E+0x38>
1000021ec:     	ldr	s1, [x0], #0x4
1000021f0:     	ldr	s2, [x2], #0x4
1000021f4:     	fsub	s1, s1, s2
1000021f8:     	fmadd	s0, s1, s1, s0
1000021fc:     	subs	x1, x1, #0x1
100002200:     	b.ne	0x1000021ec <__ZN7nanovec7kernels11l2sq_scalar17h09c98d507d5785e8E+0x20>
100002204:     	ldp	x29, x30, [sp, #0x40]
100002208:     	add	sp, sp, #0x50
10000220c:     	ret
100002210:     	str	xzr, [sp, #0x10]
100002214:     	adrp	x4, 0x10004c000 <dyld_stub_binder+0x10004c000>
100002218:     	add	x4, x4, #0x3d8
10000221c:     	mov	x1, sp
100002220:     	add	x2, sp, #0x8
100002224:     	add	x3, sp, #0x10
100002228:     	mov	w0, #0x0                ; =0
10000222c:     	bl	0x10003c5bc <__ZN4core9panicking13assert_failed17hdf7febc60e2edf56E>

