0000000000015b5c <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)>:
   15b5c:	b9401009 	ldr	w9, [x0, #16]
   15b60:	aa0003e8 	mov	x8, x0
   15b64:	aa1f03e0 	mov	x0, xzr
   15b68:	340008e9 	cbz	w9, 15c84 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x128>
   15b6c:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   15b70:	f9000bf9 	str	x25, [sp, #16]
   15b74:	a9025ff8 	stp	x24, x23, [sp, #32]
   15b78:	a90357f6 	stp	x22, x21, [sp, #48]
   15b7c:	a9044ff4 	stp	x20, x19, [sp, #64]
   15b80:	910003fd 	mov	x29, sp
   15b84:	f9400515 	ldr	x21, [x8, #8]
   15b88:	b4000755 	cbz	x21, 15c70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x114>
   15b8c:	a9404c34 	ldp	x20, x19, [x1]
   15b90:	8b0902b6 	add	x22, x21, x9
   15b94:	b0000177 	adrp	x23, 42000 <std::__1::__itoa::__pow10_128+0x80>
   15b98:	911216f7 	add	x23, x23, #0x485
   15b9c:	394002a8 	ldrb	w8, [x21]
   15ba0:	7100511f 	cmp	w8, #0x14
   15ba4:	540002e1 	b.ne	15c00 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xa4>  // b.any
   15ba8:	aa1503f8 	mov	x24, x21
   15bac:	38401f19 	ldrb	w25, [x24, #1]!
   15bb0:	eb19027f 	cmp	x19, x25
   15bb4:	54000101 	b.ne	15bd4 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x78>  // b.any
   15bb8:	91000aa0 	add	x0, x21, #0x2
   15bbc:	aa1403e1 	mov	x1, x20
   15bc0:	aa1303e2 	mov	x2, x19
   15bc4:	97ffb71b 	bl	3830 <bcmp@plt>
   15bc8:	2a0003e8 	mov	w8, w0
   15bcc:	aa1503e0 	mov	x0, x21
   15bd0:	34000508 	cbz	w8, 15c70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x114>
   15bd4:	11000728 	add	w8, w25, #0x1
   15bd8:	8b280309 	add	x9, x24, w8, uxtb
   15bdc:	39400128 	ldrb	w8, [x9]
   15be0:	71007d1f 	cmp	w8, #0x1f
   15be4:	91000535 	add	x21, x9, #0x1
   15be8:	54000149 	b.ls	15c10 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xb4>  // b.plast
   15bec:	363003a8 	tbz	w8, #6, 15c60 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x104>
   15bf0:	b8401128 	ldur	w8, [x9, #1]
   15bf4:	8b080128 	add	x8, x9, x8
   15bf8:	91001515 	add	x21, x8, #0x5
   15bfc:	14000019 	b	15c60 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x104>
   15c00:	aa1503e9 	mov	x9, x21
   15c04:	71007d1f 	cmp	w8, #0x1f
   15c08:	910006b5 	add	x21, x21, #0x1
   15c0c:	54ffff08 	b.hi	15bec <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x90>  // b.pmore
   15c10:	7100351f 	cmp	w8, #0xd
   15c14:	54000088 	b.hi	15c24 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xc8>  // b.pmore
   15c18:	38684ae8 	ldrb	w8, [x23, w8, uxtw]
   15c1c:	8b0802b5 	add	x21, x21, x8
   15c20:	14000010 	b	15c60 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x104>
   15c24:	121f0d09 	and	w9, w8, #0x1e
   15c28:	7100393f 	cmp	w9, #0xe
   15c2c:	540000c1 	b.ne	15c44 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xe8>  // b.any
   15c30:	aa1503e0 	mov	x0, x21
   15c34:	97ffb75b 	bl	39a0 <strlen@plt>
   15c38:	8b0002a8 	add	x8, x21, x0
   15c3c:	91000515 	add	x21, x8, #0x1
   15c40:	14000008 	b	15c60 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x104>
   15c44:	7100451f 	cmp	w8, #0x11
   15c48:	540000c1 	b.ne	15c60 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x104>  // b.any
   15c4c:	2a1f03e8 	mov	w8, wzr
   15c50:	b8685aa9 	ldr	w9, [x21, w8, uxtw #2]
   15c54:	11000508 	add	w8, w8, #0x1
   15c58:	35ffffc9 	cbnz	w9, 15c50 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xf4>
   15c5c:	8b284ab5 	add	x21, x21, w8, uxtw #2
   15c60:	eb1602bf 	cmp	x21, x22
   15c64:	aa1f03e0 	mov	x0, xzr
   15c68:	54000042 	b.cs	15c70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x114>  // b.hs, b.nlast
   15c6c:	b5fff995 	cbnz	x21, 15b9c <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x40>
   15c70:	a9444ff4 	ldp	x20, x19, [sp, #64]
   15c74:	f9400bf9 	ldr	x25, [sp, #16]
   15c78:	a94357f6 	ldp	x22, x21, [sp, #48]
   15c7c:	a9425ff8 	ldp	x24, x23, [sp, #32]
   15c80:	a8c57bfd 	ldp	x29, x30, [sp], #80
   15c84:	d65f03c0 	ret

0000000000019bb4 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const>:
   19bb4:	b9401009 	ldr	w9, [x0, #16]
   19bb8:	aa0003e8 	mov	x8, x0
   19bbc:	aa1f03e0 	mov	x0, xzr
   19bc0:	340008e9 	cbz	w9, 19cdc <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x128>
   19bc4:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   19bc8:	f9000bf9 	str	x25, [sp, #16]
   19bcc:	a9025ff8 	stp	x24, x23, [sp, #32]
   19bd0:	a90357f6 	stp	x22, x21, [sp, #48]
   19bd4:	a9044ff4 	stp	x20, x19, [sp, #64]
   19bd8:	910003fd 	mov	x29, sp
   19bdc:	f9400515 	ldr	x21, [x8, #8]
   19be0:	b4000755 	cbz	x21, 19cc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x114>
   19be4:	a9404c34 	ldp	x20, x19, [x1]
   19be8:	8b0902b6 	add	x22, x21, x9
   19bec:	b0000157 	adrp	x23, 42000 <std::__1::__itoa::__pow10_128+0x80>
   19bf0:	911216f7 	add	x23, x23, #0x485
   19bf4:	394002a8 	ldrb	w8, [x21]
   19bf8:	7100511f 	cmp	w8, #0x14
   19bfc:	540002e1 	b.ne	19c58 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xa4>  // b.any
   19c00:	aa1503f8 	mov	x24, x21
   19c04:	38401f19 	ldrb	w25, [x24, #1]!
   19c08:	eb19027f 	cmp	x19, x25
   19c0c:	54000101 	b.ne	19c2c <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x78>  // b.any
   19c10:	91000aa0 	add	x0, x21, #0x2
   19c14:	aa1403e1 	mov	x1, x20
   19c18:	aa1303e2 	mov	x2, x19
   19c1c:	97ffa705 	bl	3830 <bcmp@plt>
   19c20:	2a0003e8 	mov	w8, w0
   19c24:	aa1503e0 	mov	x0, x21
   19c28:	34000508 	cbz	w8, 19cc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x114>
   19c2c:	11000728 	add	w8, w25, #0x1
   19c30:	8b280309 	add	x9, x24, w8, uxtb
   19c34:	39400128 	ldrb	w8, [x9]
   19c38:	71007d1f 	cmp	w8, #0x1f
   19c3c:	91000535 	add	x21, x9, #0x1
   19c40:	54000149 	b.ls	19c68 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xb4>  // b.plast
   19c44:	363003a8 	tbz	w8, #6, 19cb8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x104>
   19c48:	b8401128 	ldur	w8, [x9, #1]
   19c4c:	8b080128 	add	x8, x9, x8
   19c50:	91001515 	add	x21, x8, #0x5
   19c54:	14000019 	b	19cb8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x104>
   19c58:	aa1503e9 	mov	x9, x21
   19c5c:	71007d1f 	cmp	w8, #0x1f
   19c60:	910006b5 	add	x21, x21, #0x1
   19c64:	54ffff08 	b.hi	19c44 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x90>  // b.pmore
   19c68:	7100351f 	cmp	w8, #0xd
   19c6c:	54000088 	b.hi	19c7c <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xc8>  // b.pmore
   19c70:	38684ae8 	ldrb	w8, [x23, w8, uxtw]
   19c74:	8b0802b5 	add	x21, x21, x8
   19c78:	14000010 	b	19cb8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x104>
   19c7c:	121f0d09 	and	w9, w8, #0x1e
   19c80:	7100393f 	cmp	w9, #0xe
   19c84:	540000c1 	b.ne	19c9c <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xe8>  // b.any
   19c88:	aa1503e0 	mov	x0, x21
   19c8c:	97ffa745 	bl	39a0 <strlen@plt>
   19c90:	8b0002a8 	add	x8, x21, x0
   19c94:	91000515 	add	x21, x8, #0x1
   19c98:	14000008 	b	19cb8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x104>
   19c9c:	7100451f 	cmp	w8, #0x11
   19ca0:	540000c1 	b.ne	19cb8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x104>  // b.any
   19ca4:	2a1f03e8 	mov	w8, wzr
   19ca8:	b8685aa9 	ldr	w9, [x21, w8, uxtw #2]
   19cac:	11000508 	add	w8, w8, #0x1
   19cb0:	35ffffc9 	cbnz	w9, 19ca8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xf4>
   19cb4:	8b284ab5 	add	x21, x21, w8, uxtw #2
   19cb8:	eb1602bf 	cmp	x21, x22
   19cbc:	aa1f03e0 	mov	x0, xzr
   19cc0:	54000042 	b.cs	19cc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x114>  // b.hs, b.nlast
   19cc4:	b5fff995 	cbnz	x21, 19bf4 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x40>
   19cc8:	a9444ff4 	ldp	x20, x19, [sp, #64]
   19ccc:	f9400bf9 	ldr	x25, [sp, #16]
   19cd0:	a94357f6 	ldp	x22, x21, [sp, #48]
   19cd4:	a9425ff8 	ldp	x24, x23, [sp, #32]
   19cd8:	a8c57bfd 	ldp	x29, x30, [sp], #80
   19cdc:	d65f03c0 	ret

0000000000023f80 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)>:
   23f80:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   23f84:	f9000bf9 	str	x25, [sp, #16]
   23f88:	a9025ff8 	stp	x24, x23, [sp, #32]
   23f8c:	a90357f6 	stp	x22, x21, [sp, #48]
   23f90:	a9044ff4 	stp	x20, x19, [sp, #64]
   23f94:	910003fd 	mov	x29, sp
   23f98:	f9400009 	ldr	x9, [x0]
   23f9c:	f9400128 	ldr	x8, [x9]
   23fa0:	b40003e8 	cbz	x8, 2401c <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x9c>
   23fa4:	91006135 	add	x21, x9, #0x18
   23fa8:	aa0203f3 	mov	x19, x2
   23fac:	aa0103f4 	mov	x20, x1
   23fb0:	8b0802b6 	add	x22, x21, x8
   23fb4:	52a28017 	mov	w23, #0x14000000            	// #335544320
   23fb8:	1400000d 	b	23fec <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x6c>
   23fbc:	11000f28 	add	w8, w25, #0x3
   23fc0:	6b17031f 	cmp	w24, w23
   23fc4:	121e5908 	and	w8, w8, #0x1fffffc
   23fc8:	8b0802a8 	add	x8, x21, x8
   23fcc:	91001108 	add	x8, x8, #0x4
   23fd0:	9a950108 	csel	x8, x8, x21, eq	// eq = none
   23fd4:	b9400109 	ldr	w9, [x8]
   23fd8:	92405d29 	and	x9, x9, #0xffffff
   23fdc:	8b090108 	add	x8, x8, x9
   23fe0:	91001115 	add	x21, x8, #0x4
   23fe4:	eb1602bf 	cmp	x21, x22
   23fe8:	540001a2 	b.cs	2401c <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x9c>  // b.hs, b.nlast
   23fec:	b94002a8 	ldr	w8, [x21]
   23ff0:	12081d18 	and	w24, w8, #0xff000000
   23ff4:	92405d19 	and	x25, x8, #0xffffff
   23ff8:	6b17031f 	cmp	w24, w23
   23ffc:	fa590260 	ccmp	x19, x25, #0x0, eq	// eq = none
   24000:	54fffde1 	b.ne	23fbc <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x3c>  // b.any
   24004:	910012a0 	add	x0, x21, #0x4
   24008:	aa1403e1 	mov	x1, x20
   2400c:	aa1303e2 	mov	x2, x19
   24010:	97ff7e08 	bl	3830 <bcmp@plt>
   24014:	35fffd40 	cbnz	w0, 23fbc <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x3c>
   24018:	14000002 	b	24020 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0xa0>
   2401c:	aa1f03f5 	mov	x21, xzr
   24020:	aa1503e0 	mov	x0, x21
   24024:	a9444ff4 	ldp	x20, x19, [sp, #64]
   24028:	f9400bf9 	ldr	x25, [sp, #16]
   2402c:	a94357f6 	ldp	x22, x21, [sp, #48]
   24030:	a9425ff8 	ldp	x24, x23, [sp, #32]
   24034:	a8c57bfd 	ldp	x29, x30, [sp], #80
   24038:	d65f03c0 	ret

00000000000257f4 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const>:
   257f4:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   257f8:	f9000bf9 	str	x25, [sp, #16]
   257fc:	a9025ff8 	stp	x24, x23, [sp, #32]
   25800:	a90357f6 	stp	x22, x21, [sp, #48]
   25804:	a9044ff4 	stp	x20, x19, [sp, #64]
   25808:	910003fd 	mov	x29, sp
   2580c:	f9400009 	ldr	x9, [x0]
   25810:	f9400128 	ldr	x8, [x9]
   25814:	b40003e8 	cbz	x8, 25890 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x9c>
   25818:	91006135 	add	x21, x9, #0x18
   2581c:	aa0203f3 	mov	x19, x2
   25820:	aa0103f4 	mov	x20, x1
   25824:	8b0802b6 	add	x22, x21, x8
   25828:	52a28017 	mov	w23, #0x14000000            	// #335544320
   2582c:	1400000d 	b	25860 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x6c>
   25830:	11000f28 	add	w8, w25, #0x3
   25834:	6b17031f 	cmp	w24, w23
   25838:	121e5908 	and	w8, w8, #0x1fffffc
   2583c:	8b0802a8 	add	x8, x21, x8
   25840:	91001108 	add	x8, x8, #0x4
   25844:	9a950108 	csel	x8, x8, x21, eq	// eq = none
   25848:	b9400109 	ldr	w9, [x8]
   2584c:	92405d29 	and	x9, x9, #0xffffff
   25850:	8b090108 	add	x8, x8, x9
   25854:	91001115 	add	x21, x8, #0x4
   25858:	eb1602bf 	cmp	x21, x22
   2585c:	540001a2 	b.cs	25890 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x9c>  // b.hs, b.nlast
   25860:	b94002a8 	ldr	w8, [x21]
   25864:	12081d18 	and	w24, w8, #0xff000000
   25868:	92405d19 	and	x25, x8, #0xffffff
   2586c:	6b17031f 	cmp	w24, w23
   25870:	fa590260 	ccmp	x19, x25, #0x0, eq	// eq = none
   25874:	54fffde1 	b.ne	25830 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x3c>  // b.any
   25878:	910012a0 	add	x0, x21, #0x4
   2587c:	aa1403e1 	mov	x1, x20
   25880:	aa1303e2 	mov	x2, x19
   25884:	97ff77eb 	bl	3830 <bcmp@plt>
   25888:	35fffd40 	cbnz	w0, 25830 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x3c>
   2588c:	14000002 	b	25894 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0xa0>
   25890:	aa1f03f5 	mov	x21, xzr
   25894:	aa1503e0 	mov	x0, x21
   25898:	a9444ff4 	ldp	x20, x19, [sp, #64]
   2589c:	f9400bf9 	ldr	x25, [sp, #16]
   258a0:	a94357f6 	ldp	x22, x21, [sp, #48]
   258a4:	a9425ff8 	ldp	x24, x23, [sp, #32]
   258a8:	a8c57bfd 	ldp	x29, x30, [sp], #80
   258ac:	d65f03c0 	ret

