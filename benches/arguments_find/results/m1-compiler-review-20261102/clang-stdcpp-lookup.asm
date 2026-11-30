0000000000016a8c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)>:
   16a8c:	b9401009 	ldr	w9, [x0, #16]
   16a90:	aa0003e8 	mov	x8, x0
   16a94:	aa1f03e0 	mov	x0, xzr
   16a98:	34000949 	cbz	w9, 16bc0 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x134>
   16a9c:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   16aa0:	f9000bf9 	str	x25, [sp, #16]
   16aa4:	a9025ff8 	stp	x24, x23, [sp, #32]
   16aa8:	a90357f6 	stp	x22, x21, [sp, #48]
   16aac:	a9044ff4 	stp	x20, x19, [sp, #64]
   16ab0:	910003fd 	mov	x29, sp
   16ab4:	f9400515 	ldr	x21, [x8, #8]
   16ab8:	b40007b5 	cbz	x21, 16bac <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x120>
   16abc:	a9405033 	ldp	x19, x20, [x1]
   16ac0:	8b0902b6 	add	x22, x21, x9
   16ac4:	900001b7 	adrp	x23, 4a000 <std::__unicode::__v16_0_0::__incb_edges+0x880>
   16ac8:	911976f7 	add	x23, x23, #0x65d
   16acc:	394002a8 	ldrb	w8, [x21]
   16ad0:	7100511f 	cmp	w8, #0x14
   16ad4:	54000301 	b.ne	16b34 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xa8>  // b.any
   16ad8:	aa1503f8 	mov	x24, x21
   16adc:	38401f19 	ldrb	w25, [x24, #1]!
   16ae0:	eb19027f 	cmp	x19, x25
   16ae4:	54000121 	b.ne	16b08 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x7c>  // b.any
   16ae8:	34000619 	cbz	w25, 16ba8 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x11c>
   16aec:	91000700 	add	x0, x24, #0x1
   16af0:	aa1403e1 	mov	x1, x20
   16af4:	aa1303e2 	mov	x2, x19
   16af8:	97ffb4aa 	bl	3da0 <bcmp@plt>
   16afc:	2a0003e8 	mov	w8, w0
   16b00:	aa1503e0 	mov	x0, x21
   16b04:	34000548 	cbz	w8, 16bac <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x120>
   16b08:	11000728 	add	w8, w25, #0x1
   16b0c:	8b280309 	add	x9, x24, w8, uxtb
   16b10:	39400128 	ldrb	w8, [x9]
   16b14:	71007d1f 	cmp	w8, #0x1f
   16b18:	91000535 	add	x21, x9, #0x1
   16b1c:	54000149 	b.ls	16b44 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xb8>  // b.plast
   16b20:	363003a8 	tbz	w8, #6, 16b94 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x108>
   16b24:	b8401128 	ldur	w8, [x9, #1]
   16b28:	8b080128 	add	x8, x9, x8
   16b2c:	91001515 	add	x21, x8, #0x5
   16b30:	14000019 	b	16b94 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x108>
   16b34:	aa1503e9 	mov	x9, x21
   16b38:	71007d1f 	cmp	w8, #0x1f
   16b3c:	910006b5 	add	x21, x21, #0x1
   16b40:	54ffff08 	b.hi	16b20 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x94>  // b.pmore
   16b44:	7100351f 	cmp	w8, #0xd
   16b48:	54000088 	b.hi	16b58 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xcc>  // b.pmore
   16b4c:	38684ae8 	ldrb	w8, [x23, w8, uxtw]
   16b50:	8b0802b5 	add	x21, x21, x8
   16b54:	14000010 	b	16b94 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x108>
   16b58:	121f0d09 	and	w9, w8, #0x1e
   16b5c:	7100393f 	cmp	w9, #0xe
   16b60:	540000c1 	b.ne	16b78 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xec>  // b.any
   16b64:	aa1503e0 	mov	x0, x21
   16b68:	97ffb356 	bl	38c0 <strlen@plt>
   16b6c:	8b0002a8 	add	x8, x21, x0
   16b70:	91000515 	add	x21, x8, #0x1
   16b74:	14000008 	b	16b94 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x108>
   16b78:	7100451f 	cmp	w8, #0x11
   16b7c:	540000c1 	b.ne	16b94 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x108>  // b.any
   16b80:	2a1f03e8 	mov	w8, wzr
   16b84:	b8685aa9 	ldr	w9, [x21, w8, uxtw #2]
   16b88:	11000508 	add	w8, w8, #0x1
   16b8c:	35ffffc9 	cbnz	w9, 16b84 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xf8>
   16b90:	8b284ab5 	add	x21, x21, w8, uxtw #2
   16b94:	eb1602bf 	cmp	x21, x22
   16b98:	aa1f03e0 	mov	x0, xzr
   16b9c:	54000082 	b.cs	16bac <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x120>  // b.hs, b.nlast
   16ba0:	b5fff975 	cbnz	x21, 16acc <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x40>
   16ba4:	14000002 	b	16bac <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x120>
   16ba8:	aa1503e0 	mov	x0, x21
   16bac:	a9444ff4 	ldp	x20, x19, [sp, #64]
   16bb0:	f9400bf9 	ldr	x25, [sp, #16]
   16bb4:	a94357f6 	ldp	x22, x21, [sp, #48]
   16bb8:	a9425ff8 	ldp	x24, x23, [sp, #32]
   16bbc:	a8c57bfd 	ldp	x29, x30, [sp], #80
   16bc0:	d65f03c0 	ret

000000000001a850 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const>:
   1a850:	b9401009 	ldr	w9, [x0, #16]
   1a854:	aa0003e8 	mov	x8, x0
   1a858:	aa1f03e0 	mov	x0, xzr
   1a85c:	34000949 	cbz	w9, 1a984 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x134>
   1a860:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   1a864:	f9000bf9 	str	x25, [sp, #16]
   1a868:	a9025ff8 	stp	x24, x23, [sp, #32]
   1a86c:	a90357f6 	stp	x22, x21, [sp, #48]
   1a870:	a9044ff4 	stp	x20, x19, [sp, #64]
   1a874:	910003fd 	mov	x29, sp
   1a878:	f9400515 	ldr	x21, [x8, #8]
   1a87c:	b40007b5 	cbz	x21, 1a970 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x120>
   1a880:	a9405033 	ldp	x19, x20, [x1]
   1a884:	8b0902b6 	add	x22, x21, x9
   1a888:	90000197 	adrp	x23, 4a000 <std::__unicode::__v16_0_0::__incb_edges+0x880>
   1a88c:	911976f7 	add	x23, x23, #0x65d
   1a890:	394002a8 	ldrb	w8, [x21]
   1a894:	7100511f 	cmp	w8, #0x14
   1a898:	54000301 	b.ne	1a8f8 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xa8>  // b.any
   1a89c:	aa1503f8 	mov	x24, x21
   1a8a0:	38401f19 	ldrb	w25, [x24, #1]!
   1a8a4:	eb19027f 	cmp	x19, x25
   1a8a8:	54000121 	b.ne	1a8cc <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x7c>  // b.any
   1a8ac:	34000619 	cbz	w25, 1a96c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x11c>
   1a8b0:	91000700 	add	x0, x24, #0x1
   1a8b4:	aa1403e1 	mov	x1, x20
   1a8b8:	aa1303e2 	mov	x2, x19
   1a8bc:	97ffa539 	bl	3da0 <bcmp@plt>
   1a8c0:	2a0003e8 	mov	w8, w0
   1a8c4:	aa1503e0 	mov	x0, x21
   1a8c8:	34000548 	cbz	w8, 1a970 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x120>
   1a8cc:	11000728 	add	w8, w25, #0x1
   1a8d0:	8b280309 	add	x9, x24, w8, uxtb
   1a8d4:	39400128 	ldrb	w8, [x9]
   1a8d8:	71007d1f 	cmp	w8, #0x1f
   1a8dc:	91000535 	add	x21, x9, #0x1
   1a8e0:	54000149 	b.ls	1a908 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xb8>  // b.plast
   1a8e4:	363003a8 	tbz	w8, #6, 1a958 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x108>
   1a8e8:	b8401128 	ldur	w8, [x9, #1]
   1a8ec:	8b080128 	add	x8, x9, x8
   1a8f0:	91001515 	add	x21, x8, #0x5
   1a8f4:	14000019 	b	1a958 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x108>
   1a8f8:	aa1503e9 	mov	x9, x21
   1a8fc:	71007d1f 	cmp	w8, #0x1f
   1a900:	910006b5 	add	x21, x21, #0x1
   1a904:	54ffff08 	b.hi	1a8e4 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x94>  // b.pmore
   1a908:	7100351f 	cmp	w8, #0xd
   1a90c:	54000088 	b.hi	1a91c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xcc>  // b.pmore
   1a910:	38684ae8 	ldrb	w8, [x23, w8, uxtw]
   1a914:	8b0802b5 	add	x21, x21, x8
   1a918:	14000010 	b	1a958 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x108>
   1a91c:	121f0d09 	and	w9, w8, #0x1e
   1a920:	7100393f 	cmp	w9, #0xe
   1a924:	540000c1 	b.ne	1a93c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xec>  // b.any
   1a928:	aa1503e0 	mov	x0, x21
   1a92c:	97ffa3e5 	bl	38c0 <strlen@plt>
   1a930:	8b0002a8 	add	x8, x21, x0
   1a934:	91000515 	add	x21, x8, #0x1
   1a938:	14000008 	b	1a958 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x108>
   1a93c:	7100451f 	cmp	w8, #0x11
   1a940:	540000c1 	b.ne	1a958 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x108>  // b.any
   1a944:	2a1f03e8 	mov	w8, wzr
   1a948:	b8685aa9 	ldr	w9, [x21, w8, uxtw #2]
   1a94c:	11000508 	add	w8, w8, #0x1
   1a950:	35ffffc9 	cbnz	w9, 1a948 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0xf8>
   1a954:	8b284ab5 	add	x21, x21, w8, uxtw #2
   1a958:	eb1602bf 	cmp	x21, x22
   1a95c:	aa1f03e0 	mov	x0, xzr
   1a960:	54000082 	b.cs	1a970 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x120>  // b.hs, b.nlast
   1a964:	b5fff975 	cbnz	x21, 1a890 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x40>
   1a968:	14000002 	b	1a970 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const+0x120>
   1a96c:	aa1503e0 	mov	x0, x21
   1a970:	a9444ff4 	ldp	x20, x19, [sp, #64]
   1a974:	f9400bf9 	ldr	x25, [sp, #16]
   1a978:	a94357f6 	ldp	x22, x21, [sp, #48]
   1a97c:	a9425ff8 	ldp	x24, x23, [sp, #32]
   1a980:	a8c57bfd 	ldp	x29, x30, [sp], #80
   1a984:	d65f03c0 	ret

0000000000025868 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)>:
   25868:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   2586c:	f9000bf9 	str	x25, [sp, #16]
   25870:	a9025ff8 	stp	x24, x23, [sp, #32]
   25874:	a90357f6 	stp	x22, x21, [sp, #48]
   25878:	a9044ff4 	stp	x20, x19, [sp, #64]
   2587c:	910003fd 	mov	x29, sp
   25880:	f9400009 	ldr	x9, [x0]
   25884:	f9400128 	ldr	x8, [x9]
   25888:	b4000448 	cbz	x8, 25910 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xa8>
   2588c:	91006134 	add	x20, x9, #0x18
   25890:	aa0203f3 	mov	x19, x2
   25894:	aa0103f5 	mov	x21, x1
   25898:	8b080296 	add	x22, x20, x8
   2589c:	52a28017 	mov	w23, #0x14000000            	// #335544320
   258a0:	1400000e 	b	258d8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x70>
   258a4:	12005d19 	and	w25, w8, #0xffffff
   258a8:	11000f28 	add	w8, w25, #0x3
   258ac:	6b17031f 	cmp	w24, w23
   258b0:	121e5908 	and	w8, w8, #0x1fffffc
   258b4:	8b080288 	add	x8, x20, x8
   258b8:	91001108 	add	x8, x8, #0x4
   258bc:	9a940108 	csel	x8, x8, x20, eq	// eq = none
   258c0:	b9400109 	ldr	w9, [x8]
   258c4:	92405d29 	and	x9, x9, #0xffffff
   258c8:	8b090108 	add	x8, x8, x9
   258cc:	91001114 	add	x20, x8, #0x4
   258d0:	eb16029f 	cmp	x20, x22
   258d4:	540001e2 	b.cs	25910 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xa8>  // b.hs, b.nlast
   258d8:	b9400288 	ldr	w8, [x20]
   258dc:	12081d18 	and	w24, w8, #0xff000000
   258e0:	6b17031f 	cmp	w24, w23
   258e4:	54fffe01 	b.ne	258a4 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x3c>  // b.any
   258e8:	92405d19 	and	x25, x8, #0xffffff
   258ec:	eb1902bf 	cmp	x21, x25
   258f0:	54fffdc1 	b.ne	258a8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x40>  // b.any
   258f4:	34000119 	cbz	w25, 25914 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xac>
   258f8:	91001280 	add	x0, x20, #0x4
   258fc:	aa1303e1 	mov	x1, x19
   25900:	aa1503e2 	mov	x2, x21
   25904:	97ff7927 	bl	3da0 <bcmp@plt>
   25908:	35fffd00 	cbnz	w0, 258a8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x40>
   2590c:	14000002 	b	25914 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xac>
   25910:	aa1f03f4 	mov	x20, xzr
   25914:	aa1403e0 	mov	x0, x20
   25918:	a9444ff4 	ldp	x20, x19, [sp, #64]
   2591c:	f9400bf9 	ldr	x25, [sp, #16]
   25920:	a94357f6 	ldp	x22, x21, [sp, #48]
   25924:	a9425ff8 	ldp	x24, x23, [sp, #32]
   25928:	a8c57bfd 	ldp	x29, x30, [sp], #80
   2592c:	d65f03c0 	ret

00000000000270f0 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const>:
   270f0:	a9bb7bfd 	stp	x29, x30, [sp, #-80]!
   270f4:	f9000bf9 	str	x25, [sp, #16]
   270f8:	a9025ff8 	stp	x24, x23, [sp, #32]
   270fc:	a90357f6 	stp	x22, x21, [sp, #48]
   27100:	a9044ff4 	stp	x20, x19, [sp, #64]
   27104:	910003fd 	mov	x29, sp
   27108:	f9400009 	ldr	x9, [x0]
   2710c:	f9400128 	ldr	x8, [x9]
   27110:	b4000448 	cbz	x8, 27198 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xa8>
   27114:	91006134 	add	x20, x9, #0x18
   27118:	aa0203f3 	mov	x19, x2
   2711c:	aa0103f5 	mov	x21, x1
   27120:	8b080296 	add	x22, x20, x8
   27124:	52a28017 	mov	w23, #0x14000000            	// #335544320
   27128:	1400000e 	b	27160 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x70>
   2712c:	12005d19 	and	w25, w8, #0xffffff
   27130:	11000f28 	add	w8, w25, #0x3
   27134:	6b17031f 	cmp	w24, w23
   27138:	121e5908 	and	w8, w8, #0x1fffffc
   2713c:	8b080288 	add	x8, x20, x8
   27140:	91001108 	add	x8, x8, #0x4
   27144:	9a940108 	csel	x8, x8, x20, eq	// eq = none
   27148:	b9400109 	ldr	w9, [x8]
   2714c:	92405d29 	and	x9, x9, #0xffffff
   27150:	8b090108 	add	x8, x8, x9
   27154:	91001114 	add	x20, x8, #0x4
   27158:	eb16029f 	cmp	x20, x22
   2715c:	540001e2 	b.cs	27198 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xa8>  // b.hs, b.nlast
   27160:	b9400288 	ldr	w8, [x20]
   27164:	12081d18 	and	w24, w8, #0xff000000
   27168:	6b17031f 	cmp	w24, w23
   2716c:	54fffe01 	b.ne	2712c <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x3c>  // b.any
   27170:	92405d19 	and	x25, x8, #0xffffff
   27174:	eb1902bf 	cmp	x21, x25
   27178:	54fffdc1 	b.ne	27130 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x40>  // b.any
   2717c:	34000119 	cbz	w25, 2719c <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xac>
   27180:	91001280 	add	x0, x20, #0x4
   27184:	aa1303e1 	mov	x1, x19
   27188:	aa1503e2 	mov	x2, x21
   2718c:	97ff7305 	bl	3da0 <bcmp@plt>
   27190:	35fffd00 	cbnz	w0, 27130 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0x40>
   27194:	14000002 	b	2719c <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const+0xac>
   27198:	aa1f03f4 	mov	x20, xzr
   2719c:	aa1403e0 	mov	x0, x20
   271a0:	a9444ff4 	ldp	x20, x19, [sp, #64]
   271a4:	f9400bf9 	ldr	x25, [sp, #16]
   271a8:	a94357f6 	ldp	x22, x21, [sp, #48]
   271ac:	a9425ff8 	ldp	x24, x23, [sp, #32]
   271b0:	a8c57bfd 	ldp	x29, x30, [sp], #80
   271b4:	d65f03c0 	ret

