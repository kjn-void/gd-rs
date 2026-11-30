0000000000015b60 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)>:
   15b60:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   15b64:	f9000bf9 	str	x25, [sp, #16]
   15b68:	a9025ff8 	stp	x24, x23, [sp, #32]
   15b6c:	a90357f6 	stp	x22, x21, [sp, #48]
   15b70:	a9044ff4 	stp	x20, x19, [sp, #64]
   15b74:	910003fd 	mov	x29, sp
   15b78:	b9401008 	ldr	w8, [x0, #16]
   15b7c:	f9400415 	ldr	x21, [x0, #8]
   15b80:	7100011f 	cmp	w8, #0x0
   15b84:	fa401aa4 	ccmp	x21, #0x0, #0x4, ne	// ne = any
   15b88:	54000121 	b.ne	15bac <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x4c>  // b.any
   15b8c:	d2800015 	mov	x21, #0x0                   	// #0
   15b90:	aa1503e0 	mov	x0, x21
   15b94:	a9444ff4 	ldp	x20, x19, [sp, #64]
   15b98:	a94357f6 	ldp	x22, x21, [sp, #48]
   15b9c:	a9425ff8 	ldp	x24, x23, [sp, #32]
   15ba0:	f9400bf9 	ldr	x25, [sp, #16]
   15ba4:	a8c57bfd 	ldp	x29, x30, [sp], #80
   15ba8:	d65f03c0 	ret
   15bac:	a9404c34 	ldp	x20, x19, [x1]
   15bb0:	8b0802b7 	add	x23, x21, x8
   15bb4:	b0000178 	adrp	x24, 42000 <std::__1::__escaped_output_table::__entries[abi:ne210108]+0xb50>
   15bb8:	91175718 	add	x24, x24, #0x5d5
   15bbc:	14000007 	b	15bd8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x78>
   15bc0:	38684b08 	ldrb	w8, [x24, w8, uxtw]
   15bc4:	8b0802d6 	add	x22, x22, x8
   15bc8:	eb1702df 	cmp	x22, x23
   15bcc:	fa403ac4 	ccmp	x22, #0x0, #0x4, cc	// cc = lo, ul, last
   15bd0:	aa1603f5 	mov	x21, x22
   15bd4:	54fffdc0 	b.eq	15b8c <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x2c>  // b.none
   15bd8:	394002a8 	ldrb	w8, [x21]
   15bdc:	7100511f 	cmp	w8, #0x14
   15be0:	540001a1 	b.ne	15c14 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xb4>  // b.any
   15be4:	aa1503f6 	mov	x22, x21
   15be8:	38401ed9 	ldrb	w25, [x22, #1]!
   15bec:	eb19027f 	cmp	x19, x25
   15bf0:	540000c1 	b.ne	15c08 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xa8>  // b.any
   15bf4:	91000aa0 	add	x0, x21, #0x2
   15bf8:	aa1403e1 	mov	x1, x20
   15bfc:	aa1303e2 	mov	x2, x19
   15c00:	97ffb70c 	bl	3830 <bcmp@plt>
   15c04:	34fffc60 	cbz	w0, 15b90 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x30>
   15c08:	11000728 	add	w8, w25, #0x1
   15c0c:	8b2802d5 	add	x21, x22, w8, uxtb
   15c10:	394002a8 	ldrb	w8, [x21]
   15c14:	910006b6 	add	x22, x21, #0x1
   15c18:	71007d1f 	cmp	w8, #0x1f
   15c1c:	54000168 	b.hi	15c48 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xe8>  // b.pmore
   15c20:	7100351f 	cmp	w8, #0xd
   15c24:	54fffce9 	b.ls	15bc0 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x60>  // b.plast
   15c28:	121f0d09 	and	w9, w8, #0x1e
   15c2c:	7100393f 	cmp	w9, #0xe
   15c30:	54000161 	b.ne	15c5c <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0xfc>  // b.any
   15c34:	aa1603e0 	mov	x0, x22
   15c38:	97ffb75a 	bl	39a0 <strlen@plt>
   15c3c:	8b0002c8 	add	x8, x22, x0
   15c40:	91000516 	add	x22, x8, #0x1
   15c44:	17ffffe1 	b	15bc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x68>
   15c48:	3637fc08 	tbz	w8, #6, 15bc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x68>
   15c4c:	b84012a8 	ldur	w8, [x21, #1]
   15c50:	8b0802a8 	add	x8, x21, x8
   15c54:	91001516 	add	x22, x8, #0x5
   15c58:	17ffffdc 	b	15bc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x68>
   15c5c:	7100451f 	cmp	w8, #0x11
   15c60:	54fffb41 	b.ne	15bc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x68>  // b.any
   15c64:	52800008 	mov	w8, #0x0                   	// #0
   15c68:	b8685ac9 	ldr	w9, [x22, w8, uxtw #2]
   15c6c:	11000508 	add	w8, w8, #0x1
   15c70:	35ffffc9 	cbnz	w9, 15c68 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x108>
   15c74:	8b284ad6 	add	x22, x22, w8, uxtw #2
   15c78:	17ffffd4 	b	15bc8 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&)+0x68>

0000000000019d08 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const>:
   19d08:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   19d0c:	f9000bf9 	str	x25, [sp, #16]
   19d10:	a9025ff8 	stp	x24, x23, [sp, #32]
   19d14:	a90357f6 	stp	x22, x21, [sp, #48]
   19d18:	a9044ff4 	stp	x20, x19, [sp, #64]
   19d1c:	910003fd 	mov	x29, sp
   19d20:	b9401008 	ldr	w8, [x0, #16]
   19d24:	f9400415 	ldr	x21, [x0, #8]
   19d28:	7100011f 	cmp	w8, #0x0
   19d2c:	fa401aa4 	ccmp	x21, #0x0, #0x4, ne	// ne = any
   19d30:	54000121 	b.ne	19d54 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x4c>  // b.any
   19d34:	d2800015 	mov	x21, #0x0                   	// #0
   19d38:	aa1503e0 	mov	x0, x21
   19d3c:	a9444ff4 	ldp	x20, x19, [sp, #64]
   19d40:	a94357f6 	ldp	x22, x21, [sp, #48]
   19d44:	a9425ff8 	ldp	x24, x23, [sp, #32]
   19d48:	f9400bf9 	ldr	x25, [sp, #16]
   19d4c:	a8c57bfd 	ldp	x29, x30, [sp], #80
   19d50:	d65f03c0 	ret
   19d54:	a9404c34 	ldp	x20, x19, [x1]
   19d58:	8b0802b7 	add	x23, x21, x8
   19d5c:	b0000158 	adrp	x24, 42000 <std::__1::__escaped_output_table::__entries[abi:ne210108]+0xb50>
   19d60:	91175718 	add	x24, x24, #0x5d5
   19d64:	14000007 	b	19d80 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x78>
   19d68:	38684b08 	ldrb	w8, [x24, w8, uxtw]
   19d6c:	8b0802d6 	add	x22, x22, x8
   19d70:	eb1702df 	cmp	x22, x23
   19d74:	fa403ac4 	ccmp	x22, #0x0, #0x4, cc	// cc = lo, ul, last
   19d78:	aa1603f5 	mov	x21, x22
   19d7c:	54fffdc0 	b.eq	19d34 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x2c>  // b.none
   19d80:	394002a8 	ldrb	w8, [x21]
   19d84:	7100511f 	cmp	w8, #0x14
   19d88:	540001a1 	b.ne	19dbc <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xb4>  // b.any
   19d8c:	aa1503f6 	mov	x22, x21
   19d90:	38401ed9 	ldrb	w25, [x22, #1]!
   19d94:	eb19027f 	cmp	x19, x25
   19d98:	540000c1 	b.ne	19db0 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xa8>  // b.any
   19d9c:	91000aa0 	add	x0, x21, #0x2
   19da0:	aa1403e1 	mov	x1, x20
   19da4:	aa1303e2 	mov	x2, x19
   19da8:	97ffa6a2 	bl	3830 <bcmp@plt>
   19dac:	34fffc60 	cbz	w0, 19d38 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x30>
   19db0:	11000728 	add	w8, w25, #0x1
   19db4:	8b2802d5 	add	x21, x22, w8, uxtb
   19db8:	394002a8 	ldrb	w8, [x21]
   19dbc:	910006b6 	add	x22, x21, #0x1
   19dc0:	71007d1f 	cmp	w8, #0x1f
   19dc4:	54000168 	b.hi	19df0 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xe8>  // b.pmore
   19dc8:	7100351f 	cmp	w8, #0xd
   19dcc:	54fffce9 	b.ls	19d68 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x60>  // b.plast
   19dd0:	121f0d09 	and	w9, w8, #0x1e
   19dd4:	7100393f 	cmp	w9, #0xe
   19dd8:	54000161 	b.ne	19e04 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0xfc>  // b.any
   19ddc:	aa1603e0 	mov	x0, x22
   19de0:	97ffa6f0 	bl	39a0 <strlen@plt>
   19de4:	8b0002c8 	add	x8, x22, x0
   19de8:	91000516 	add	x22, x8, #0x1
   19dec:	17ffffe1 	b	19d70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x68>
   19df0:	3637fc08 	tbz	w8, #6, 19d70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x68>
   19df4:	b84012a8 	ldur	w8, [x21, #1]
   19df8:	8b0802a8 	add	x8, x21, x8
   19dfc:	91001516 	add	x22, x8, #0x5
   19e00:	17ffffdc 	b	19d70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x68>
   19e04:	7100451f 	cmp	w8, #0x11
   19e08:	54fffb41 	b.ne	19d70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x68>  // b.any
   19e0c:	52800008 	mov	w8, #0x0                   	// #0
   19e10:	b8685ac9 	ldr	w9, [x22, w8, uxtw #2]
   19e14:	11000508 	add	w8, w8, #0x1
   19e18:	35ffffc9 	cbnz	w9, 19e10 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x108>
   19e1c:	8b284ad6 	add	x22, x22, w8, uxtw #2
   19e20:	17ffffd4 	b	19d70 <gd::argument::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> > const&) const+0x68>

00000000000240c0 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)>:
   240c0:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   240c4:	f9000bf9 	str	x25, [sp, #16]
   240c8:	a9025ff8 	stp	x24, x23, [sp, #32]
   240cc:	a90357f6 	stp	x22, x21, [sp, #48]
   240d0:	a9044ff4 	stp	x20, x19, [sp, #64]
   240d4:	910003fd 	mov	x29, sp
   240d8:	f9400009 	ldr	x9, [x0]
   240dc:	f9400128 	ldr	x8, [x9]
   240e0:	b40003e8 	cbz	x8, 2415c <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x9c>
   240e4:	aa0203f3 	mov	x19, x2
   240e8:	aa0103f4 	mov	x20, x1
   240ec:	91006135 	add	x21, x9, #0x18
   240f0:	8b0802b6 	add	x22, x21, x8
   240f4:	52a28017 	mov	w23, #0x14000000            	// #335544320
   240f8:	1400000d 	b	2412c <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x6c>
   240fc:	11000f28 	add	w8, w25, #0x3
   24100:	121e5908 	and	w8, w8, #0x1fffffc
   24104:	8b0802a8 	add	x8, x21, x8
   24108:	91001108 	add	x8, x8, #0x4
   2410c:	6b17031f 	cmp	w24, w23
   24110:	9a950108 	csel	x8, x8, x21, eq	// eq = none
   24114:	b9400109 	ldr	w9, [x8]
   24118:	92405d29 	and	x9, x9, #0xffffff
   2411c:	8b090108 	add	x8, x8, x9
   24120:	91001115 	add	x21, x8, #0x4
   24124:	eb1602bf 	cmp	x21, x22
   24128:	540001a2 	b.cs	2415c <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x9c>  // b.hs, b.nlast
   2412c:	b94002a8 	ldr	w8, [x21]
   24130:	12081d18 	and	w24, w8, #0xff000000
   24134:	92405d19 	and	x25, x8, #0xffffff
   24138:	6b17031f 	cmp	w24, w23
   2413c:	fa590260 	ccmp	x19, x25, #0x0, eq	// eq = none
   24140:	54fffde1 	b.ne	240fc <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x3c>  // b.any
   24144:	910012a0 	add	x0, x21, #0x4
   24148:	aa1403e1 	mov	x1, x20
   2414c:	aa1303e2 	mov	x2, x19
   24150:	97ff7db8 	bl	3830 <bcmp@plt>
   24154:	35fffd40 	cbnz	w0, 240fc <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0x3c>
   24158:	14000002 	b	24160 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >)+0xa0>
   2415c:	d2800015 	mov	x21, #0x0                   	// #0
   24160:	aa1503e0 	mov	x0, x21
   24164:	a9444ff4 	ldp	x20, x19, [sp, #64]
   24168:	a94357f6 	ldp	x22, x21, [sp, #48]
   2416c:	a9425ff8 	ldp	x24, x23, [sp, #32]
   24170:	f9400bf9 	ldr	x25, [sp, #16]
   24174:	a8c57bfd 	ldp	x29, x30, [sp], #80
   24178:	d65f03c0 	ret

0000000000025958 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const>:
   25958:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   2595c:	f9000bf9 	str	x25, [sp, #16]
   25960:	a9025ff8 	stp	x24, x23, [sp, #32]
   25964:	a90357f6 	stp	x22, x21, [sp, #48]
   25968:	a9044ff4 	stp	x20, x19, [sp, #64]
   2596c:	910003fd 	mov	x29, sp
   25970:	f9400009 	ldr	x9, [x0]
   25974:	f9400128 	ldr	x8, [x9]
   25978:	b40003e8 	cbz	x8, 259f4 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x9c>
   2597c:	aa0203f3 	mov	x19, x2
   25980:	aa0103f4 	mov	x20, x1
   25984:	91006135 	add	x21, x9, #0x18
   25988:	8b0802b6 	add	x22, x21, x8
   2598c:	52a28017 	mov	w23, #0x14000000            	// #335544320
   25990:	1400000d 	b	259c4 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x6c>
   25994:	11000f28 	add	w8, w25, #0x3
   25998:	121e5908 	and	w8, w8, #0x1fffffc
   2599c:	8b0802a8 	add	x8, x21, x8
   259a0:	91001108 	add	x8, x8, #0x4
   259a4:	6b17031f 	cmp	w24, w23
   259a8:	9a950108 	csel	x8, x8, x21, eq	// eq = none
   259ac:	b9400109 	ldr	w9, [x8]
   259b0:	92405d29 	and	x9, x9, #0xffffff
   259b4:	8b090108 	add	x8, x8, x9
   259b8:	91001115 	add	x21, x8, #0x4
   259bc:	eb1602bf 	cmp	x21, x22
   259c0:	540001a2 	b.cs	259f4 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x9c>  // b.hs, b.nlast
   259c4:	b94002a8 	ldr	w8, [x21]
   259c8:	12081d18 	and	w24, w8, #0xff000000
   259cc:	92405d19 	and	x25, x8, #0xffffff
   259d0:	6b17031f 	cmp	w24, w23
   259d4:	fa590260 	ccmp	x19, x25, #0x0, eq	// eq = none
   259d8:	54fffde1 	b.ne	25994 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x3c>  // b.any
   259dc:	910012a0 	add	x0, x21, #0x4
   259e0:	aa1403e1 	mov	x1, x20
   259e4:	aa1303e2 	mov	x2, x19
   259e8:	97ff7792 	bl	3830 <bcmp@plt>
   259ec:	35fffd40 	cbnz	w0, 25994 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0x3c>
   259f0:	14000002 	b	259f8 <gd::argument::shared::arguments::find(std::__1::basic_string_view<char, std::__1::char_traits<char> >) const+0xa0>
   259f4:	d2800015 	mov	x21, #0x0                   	// #0
   259f8:	aa1503e0 	mov	x0, x21
   259fc:	a9444ff4 	ldp	x20, x19, [sp, #64]
   25a00:	a94357f6 	ldp	x22, x21, [sp, #48]
   25a04:	a9425ff8 	ldp	x24, x23, [sp, #32]
   25a08:	f9400bf9 	ldr	x25, [sp, #16]
   25a0c:	a8c57bfd 	ldp	x29, x30, [sp], #80
   25a10:	d65f03c0 	ret

