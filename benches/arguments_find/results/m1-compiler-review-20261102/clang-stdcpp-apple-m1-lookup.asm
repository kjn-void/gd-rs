0000000000016a90 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)>:
   16a90:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   16a94:	f9000bf9 	str	x25, [sp, #16]
   16a98:	a9025ff8 	stp	x24, x23, [sp, #32]
   16a9c:	a90357f6 	stp	x22, x21, [sp, #48]
   16aa0:	a9044ff4 	stp	x20, x19, [sp, #64]
   16aa4:	910003fd 	mov	x29, sp
   16aa8:	b9401008 	ldr	w8, [x0, #16]
   16aac:	f9400415 	ldr	x21, [x0, #8]
   16ab0:	7100011f 	cmp	w8, #0x0
   16ab4:	fa401aa4 	ccmp	x21, #0x0, #0x4, ne	// ne = any
   16ab8:	54000121 	b.ne	16adc <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x4c>  // b.any
   16abc:	d2800015 	mov	x21, #0x0                   	// #0
   16ac0:	aa1503e0 	mov	x0, x21
   16ac4:	a9444ff4 	ldp	x20, x19, [sp, #64]
   16ac8:	a94357f6 	ldp	x22, x21, [sp, #48]
   16acc:	a9425ff8 	ldp	x24, x23, [sp, #32]
   16ad0:	f9400bf9 	ldr	x25, [sp, #16]
   16ad4:	a8c57bfd 	ldp	x29, x30, [sp], #80
   16ad8:	d65f03c0 	ret
   16adc:	a9405033 	ldp	x19, x20, [x1]
   16ae0:	8b0802b7 	add	x23, x21, x8
   16ae4:	900001b8 	adrp	x24, 4a000 <std::__unicode::__v16_0_0::__incb_edges+0x7c0>
   16ae8:	911c7718 	add	x24, x24, #0x71d
   16aec:	14000007 	b	16b08 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x78>
   16af0:	38684b08 	ldrb	w8, [x24, w8, uxtw]
   16af4:	8b0802d6 	add	x22, x22, x8
   16af8:	eb1702df 	cmp	x22, x23
   16afc:	fa403ac4 	ccmp	x22, #0x0, #0x4, cc	// cc = lo, ul, last
   16b00:	aa1603f5 	mov	x21, x22
   16b04:	54fffdc0 	b.eq	16abc <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x2c>  // b.none
   16b08:	394002a8 	ldrb	w8, [x21]
   16b0c:	7100511f 	cmp	w8, #0x14
   16b10:	540001c1 	b.ne	16b48 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xb8>  // b.any
   16b14:	aa1503f6 	mov	x22, x21
   16b18:	38401ed9 	ldrb	w25, [x22, #1]!
   16b1c:	eb19027f 	cmp	x19, x25
   16b20:	540000e1 	b.ne	16b3c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xac>  // b.any
   16b24:	34fffcf9 	cbz	w25, 16ac0 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x30>
   16b28:	910006c0 	add	x0, x22, #0x1
   16b2c:	aa1403e1 	mov	x1, x20
   16b30:	aa1303e2 	mov	x2, x19
   16b34:	97ffb49b 	bl	3da0 <bcmp@plt>
   16b38:	34fffc40 	cbz	w0, 16ac0 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x30>
   16b3c:	11000728 	add	w8, w25, #0x1
   16b40:	8b2802d5 	add	x21, x22, w8, uxtb
   16b44:	394002a8 	ldrb	w8, [x21]
   16b48:	910006b6 	add	x22, x21, #0x1
   16b4c:	71007d1f 	cmp	w8, #0x1f
   16b50:	54000168 	b.hi	16b7c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xec>  // b.pmore
   16b54:	7100351f 	cmp	w8, #0xd
   16b58:	54fffcc9 	b.ls	16af0 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x60>  // b.plast
   16b5c:	121f0d09 	and	w9, w8, #0x1e
   16b60:	7100393f 	cmp	w9, #0xe
   16b64:	54000161 	b.ne	16b90 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x100>  // b.any
   16b68:	aa1603e0 	mov	x0, x22
   16b6c:	97ffb355 	bl	38c0 <strlen@plt>
   16b70:	8b0002c8 	add	x8, x22, x0
   16b74:	91000516 	add	x22, x8, #0x1
   16b78:	17ffffe0 	b	16af8 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x68>
   16b7c:	3637fbe8 	tbz	w8, #6, 16af8 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x68>
   16b80:	b84012a8 	ldur	w8, [x21, #1]
   16b84:	8b0802a8 	add	x8, x21, x8
   16b88:	91001516 	add	x22, x8, #0x5
   16b8c:	17ffffdb 	b	16af8 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x68>
   16b90:	7100451f 	cmp	w8, #0x11
   16b94:	54fffb21 	b.ne	16af8 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x68>  // b.any
   16b98:	52800008 	mov	w8, #0x0                   	// #0
   16b9c:	b8685ac9 	ldr	w9, [x22, w8, uxtw #2]
   16ba0:	11000508 	add	w8, w8, #0x1
   16ba4:	35ffffc9 	cbnz	w9, 16b9c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x10c>
   16ba8:	8b284ad6 	add	x22, x22, w8, uxtw #2
   16bac:	17ffffd3 	b	16af8 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x68>

000000000001a9b4 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const>:
   1a9b4:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   1a9b8:	f9000bf9 	str	x25, [sp, #16]
   1a9bc:	a9025ff8 	stp	x24, x23, [sp, #32]
   1a9c0:	a90357f6 	stp	x22, x21, [sp, #48]
   1a9c4:	a9044ff4 	stp	x20, x19, [sp, #64]
   1a9c8:	910003fd 	mov	x29, sp
   1a9cc:	b9401008 	ldr	w8, [x0, #16]
   1a9d0:	f9400415 	ldr	x21, [x0, #8]
   1a9d4:	7100011f 	cmp	w8, #0x0
   1a9d8:	fa401aa4 	ccmp	x21, #0x0, #0x4, ne	// ne = any
   1a9dc:	54000121 	b.ne	1aa00 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x4c>  // b.any
   1a9e0:	d2800015 	mov	x21, #0x0                   	// #0
   1a9e4:	aa1503e0 	mov	x0, x21
   1a9e8:	a9444ff4 	ldp	x20, x19, [sp, #64]
   1a9ec:	a94357f6 	ldp	x22, x21, [sp, #48]
   1a9f0:	a9425ff8 	ldp	x24, x23, [sp, #32]
   1a9f4:	f9400bf9 	ldr	x25, [sp, #16]
   1a9f8:	a8c57bfd 	ldp	x29, x30, [sp], #80
   1a9fc:	d65f03c0 	ret
   1aa00:	a9405033 	ldp	x19, x20, [x1]
   1aa04:	8b0802b7 	add	x23, x21, x8
   1aa08:	90000198 	adrp	x24, 4a000 <std::__unicode::__v16_0_0::__incb_edges+0x7c0>
   1aa0c:	911c7718 	add	x24, x24, #0x71d
   1aa10:	14000007 	b	1aa2c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x78>
   1aa14:	38684b08 	ldrb	w8, [x24, w8, uxtw]
   1aa18:	8b0802d6 	add	x22, x22, x8
   1aa1c:	eb1702df 	cmp	x22, x23
   1aa20:	fa403ac4 	ccmp	x22, #0x0, #0x4, cc	// cc = lo, ul, last
   1aa24:	aa1603f5 	mov	x21, x22
   1aa28:	54fffdc0 	b.eq	1a9e0 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x2c>  // b.none
   1aa2c:	394002a8 	ldrb	w8, [x21]
   1aa30:	7100511f 	cmp	w8, #0x14
   1aa34:	540001c1 	b.ne	1aa6c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xb8>  // b.any
   1aa38:	aa1503f6 	mov	x22, x21
   1aa3c:	38401ed9 	ldrb	w25, [x22, #1]!
   1aa40:	eb19027f 	cmp	x19, x25
   1aa44:	540000e1 	b.ne	1aa60 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xac>  // b.any
   1aa48:	34fffcf9 	cbz	w25, 1a9e4 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x30>
   1aa4c:	910006c0 	add	x0, x22, #0x1
   1aa50:	aa1403e1 	mov	x1, x20
   1aa54:	aa1303e2 	mov	x2, x19
   1aa58:	97ffa4d2 	bl	3da0 <bcmp@plt>
   1aa5c:	34fffc40 	cbz	w0, 1a9e4 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x30>
   1aa60:	11000728 	add	w8, w25, #0x1
   1aa64:	8b2802d5 	add	x21, x22, w8, uxtb
   1aa68:	394002a8 	ldrb	w8, [x21]
   1aa6c:	910006b6 	add	x22, x21, #0x1
   1aa70:	71007d1f 	cmp	w8, #0x1f
   1aa74:	54000168 	b.hi	1aaa0 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xec>  // b.pmore
   1aa78:	7100351f 	cmp	w8, #0xd
   1aa7c:	54fffcc9 	b.ls	1aa14 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x60>  // b.plast
   1aa80:	121f0d09 	and	w9, w8, #0x1e
   1aa84:	7100393f 	cmp	w9, #0xe
   1aa88:	54000161 	b.ne	1aab4 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x100>  // b.any
   1aa8c:	aa1603e0 	mov	x0, x22
   1aa90:	97ffa38c 	bl	38c0 <strlen@plt>
   1aa94:	8b0002c8 	add	x8, x22, x0
   1aa98:	91000516 	add	x22, x8, #0x1
   1aa9c:	17ffffe0 	b	1aa1c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x68>
   1aaa0:	3637fbe8 	tbz	w8, #6, 1aa1c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x68>
   1aaa4:	b84012a8 	ldur	w8, [x21, #1]
   1aaa8:	8b0802a8 	add	x8, x21, x8
   1aaac:	91001516 	add	x22, x8, #0x5
   1aab0:	17ffffdb 	b	1aa1c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x68>
   1aab4:	7100451f 	cmp	w8, #0x11
   1aab8:	54fffb21 	b.ne	1aa1c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x68>  // b.any
   1aabc:	52800008 	mov	w8, #0x0                   	// #0
   1aac0:	b8685ac9 	ldr	w9, [x22, w8, uxtw #2]
   1aac4:	11000508 	add	w8, w8, #0x1
   1aac8:	35ffffc9 	cbnz	w9, 1aac0 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x10c>
   1aacc:	8b284ad6 	add	x22, x22, w8, uxtw #2
   1aad0:	17ffffd3 	b	1aa1c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x68>

0000000000025950 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)>:
   25950:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   25954:	f9000bf9 	str	x25, [sp, #16]
   25958:	a9025ff8 	stp	x24, x23, [sp, #32]
   2595c:	a90357f6 	stp	x22, x21, [sp, #48]
   25960:	a9044ff4 	stp	x20, x19, [sp, #64]
   25964:	910003fd 	mov	x29, sp
   25968:	f9400009 	ldr	x9, [x0]
   2596c:	f9400128 	ldr	x8, [x9]
   25970:	b4000448 	cbz	x8, 259f8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xa8>
   25974:	aa0203f3 	mov	x19, x2
   25978:	aa0103f4 	mov	x20, x1
   2597c:	91006135 	add	x21, x9, #0x18
   25980:	8b0802b6 	add	x22, x21, x8
   25984:	52a28017 	mov	w23, #0x14000000            	// #335544320
   25988:	1400000e 	b	259c0 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x70>
   2598c:	12005d19 	and	w25, w8, #0xffffff
   25990:	11000f28 	add	w8, w25, #0x3
   25994:	121e5908 	and	w8, w8, #0x1fffffc
   25998:	8b0802a8 	add	x8, x21, x8
   2599c:	91001108 	add	x8, x8, #0x4
   259a0:	6b17031f 	cmp	w24, w23
   259a4:	9a950108 	csel	x8, x8, x21, eq	// eq = none
   259a8:	b9400109 	ldr	w9, [x8]
   259ac:	92405d29 	and	x9, x9, #0xffffff
   259b0:	8b090108 	add	x8, x8, x9
   259b4:	91001115 	add	x21, x8, #0x4
   259b8:	eb1602bf 	cmp	x21, x22
   259bc:	540001e2 	b.cs	259f8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xa8>  // b.hs, b.nlast
   259c0:	b94002a8 	ldr	w8, [x21]
   259c4:	12081d18 	and	w24, w8, #0xff000000
   259c8:	6b17031f 	cmp	w24, w23
   259cc:	54fffe01 	b.ne	2598c <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x3c>  // b.any
   259d0:	92405d19 	and	x25, x8, #0xffffff
   259d4:	eb19029f 	cmp	x20, x25
   259d8:	54fffdc1 	b.ne	25990 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x40>  // b.any
   259dc:	34000119 	cbz	w25, 259fc <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xac>
   259e0:	910012a0 	add	x0, x21, #0x4
   259e4:	aa1303e1 	mov	x1, x19
   259e8:	aa1403e2 	mov	x2, x20
   259ec:	97ff78ed 	bl	3da0 <bcmp@plt>
   259f0:	35fffd00 	cbnz	w0, 25990 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x40>
   259f4:	14000002 	b	259fc <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xac>
   259f8:	d2800015 	mov	x21, #0x0                   	// #0
   259fc:	aa1503e0 	mov	x0, x21
   25a00:	a9444ff4 	ldp	x20, x19, [sp, #64]
   25a04:	a94357f6 	ldp	x22, x21, [sp, #48]
   25a08:	a9425ff8 	ldp	x24, x23, [sp, #32]
   25a0c:	f9400bf9 	ldr	x25, [sp, #16]
   25a10:	a8c57bfd 	ldp	x29, x30, [sp], #80
   25a14:	d65f03c0 	ret

00000000000271fc <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const>:
   271fc:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   27200:	f9000bf9 	str	x25, [sp, #16]
   27204:	a9025ff8 	stp	x24, x23, [sp, #32]
   27208:	a90357f6 	stp	x22, x21, [sp, #48]
   2720c:	a9044ff4 	stp	x20, x19, [sp, #64]
   27210:	910003fd 	mov	x29, sp
   27214:	f9400009 	ldr	x9, [x0]
   27218:	f9400128 	ldr	x8, [x9]
   2721c:	b4000448 	cbz	x8, 272a4 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xa8>
   27220:	aa0203f3 	mov	x19, x2
   27224:	aa0103f4 	mov	x20, x1
   27228:	91006135 	add	x21, x9, #0x18
   2722c:	8b0802b6 	add	x22, x21, x8
   27230:	52a28017 	mov	w23, #0x14000000            	// #335544320
   27234:	1400000e 	b	2726c <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x70>
   27238:	12005d19 	and	w25, w8, #0xffffff
   2723c:	11000f28 	add	w8, w25, #0x3
   27240:	121e5908 	and	w8, w8, #0x1fffffc
   27244:	8b0802a8 	add	x8, x21, x8
   27248:	91001108 	add	x8, x8, #0x4
   2724c:	6b17031f 	cmp	w24, w23
   27250:	9a950108 	csel	x8, x8, x21, eq	// eq = none
   27254:	b9400109 	ldr	w9, [x8]
   27258:	92405d29 	and	x9, x9, #0xffffff
   2725c:	8b090108 	add	x8, x8, x9
   27260:	91001115 	add	x21, x8, #0x4
   27264:	eb1602bf 	cmp	x21, x22
   27268:	540001e2 	b.cs	272a4 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xa8>  // b.hs, b.nlast
   2726c:	b94002a8 	ldr	w8, [x21]
   27270:	12081d18 	and	w24, w8, #0xff000000
   27274:	6b17031f 	cmp	w24, w23
   27278:	54fffe01 	b.ne	27238 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x3c>  // b.any
   2727c:	92405d19 	and	x25, x8, #0xffffff
   27280:	eb19029f 	cmp	x20, x25
   27284:	54fffdc1 	b.ne	2723c <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x40>  // b.any
   27288:	34000119 	cbz	w25, 272a8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xac>
   2728c:	910012a0 	add	x0, x21, #0x4
   27290:	aa1303e1 	mov	x1, x19
   27294:	aa1403e2 	mov	x2, x20
   27298:	97ff72c2 	bl	3da0 <bcmp@plt>
   2729c:	35fffd00 	cbnz	w0, 2723c <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x40>
   272a0:	14000002 	b	272a8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xac>
   272a4:	d2800015 	mov	x21, #0x0                   	// #0
   272a8:	aa1503e0 	mov	x0, x21
   272ac:	a9444ff4 	ldp	x20, x19, [sp, #64]
   272b0:	a94357f6 	ldp	x22, x21, [sp, #48]
   272b4:	a9425ff8 	ldp	x24, x23, [sp, #32]
   272b8:	f9400bf9 	ldr	x25, [sp, #16]
   272bc:	a8c57bfd 	ldp	x29, x30, [sp], #80
   272c0:	d65f03c0 	ret

