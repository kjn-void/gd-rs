000000000001a820 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)>:
   1a820:	a9bc7bfd 	stp	x29, x30, [sp, #-64]!
   1a824:	910003fd 	mov	x29, sp
   1a828:	a90153f3 	stp	x19, x20, [sp, #16]
   1a82c:	b9401014 	ldr	w20, [x0, #16]
   1a830:	340002b4 	cbz	w20, 1a884 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x64>
   1a834:	f9400403 	ldr	x3, [x0, #8]
   1a838:	b4000263 	cbz	x3, 1a884 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x64>
   1a83c:	8b344074 	add	x20, x3, w20, uxtw
   1a840:	a9025bf5 	stp	x21, x22, [sp, #32]
   1a844:	f0000276 	adrp	x22, 69000 <std::__unicode::__v16_0_0::__width_edges+0xf0>
   1a848:	aa0103f5 	mov	x21, x1
   1a84c:	912142d6 	add	x22, x22, #0x850
   1a850:	39400060 	ldrb	w0, [x3]
   1a854:	7100501f 	cmp	w0, #0x14
   1a858:	540002a0 	b.eq	1a8ac <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x8c>  // b.none
   1a85c:	91000473 	add	x19, x3, #0x1
   1a860:	71007c1f 	cmp	w0, #0x1f
   1a864:	540001a8 	b.hi	1a898 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x78>  // b.pmore
   1a868:	7100341f 	cmp	w0, #0xd
   1a86c:	54000348 	b.hi	1a8d4 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xb4>  // b.pmore
   1a870:	3860cac3 	ldrb	w3, [x22, w0, sxtw]
   1a874:	8b030263 	add	x3, x19, x3
   1a878:	eb14007f 	cmp	x3, x20
   1a87c:	54fffea3 	b.cc	1a850 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x30>  // b.lo, b.ul, b.last
   1a880:	a9425bf5 	ldp	x21, x22, [sp, #32]
   1a884:	d2800003 	mov	x3, #0x0                   	// #0
   1a888:	a94153f3 	ldp	x19, x20, [sp, #16]
   1a88c:	aa0303e0 	mov	x0, x3
   1a890:	a8c47bfd 	ldp	x29, x30, [sp], #64
   1a894:	d65f03c0 	ret
   1a898:	363002a0 	tbz	w0, #6, 1a8ec <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xcc>
   1a89c:	b8401060 	ldur	w0, [x3, #1]
   1a8a0:	91001400 	add	x0, x0, #0x5
   1a8a4:	8b000063 	add	x3, x3, x0
   1a8a8:	17fffff4 	b	1a878 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x58>
   1a8ac:	f94002a2 	ldr	x2, [x21]
   1a8b0:	39400473 	ldrb	w19, [x3, #1]
   1a8b4:	eb33405f 	cmp	x2, w19, uxtw
   1a8b8:	540001e0 	b.eq	1a8f4 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xd4>  // b.none
   1a8bc:	11000664 	add	w4, w19, #0x1
   1a8c0:	92401c84 	and	x4, x4, #0xff
   1a8c4:	91000484 	add	x4, x4, #0x1
   1a8c8:	8b040063 	add	x3, x3, x4
   1a8cc:	39400060 	ldrb	w0, [x3]
   1a8d0:	17ffffe3 	b	1a85c <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x3c>
   1a8d4:	51003802 	sub	w2, w0, #0xe
   1a8d8:	12001c42 	and	w2, w2, #0xff
   1a8dc:	7100045f 	cmp	w2, #0x1
   1a8e0:	54000229 	b.ls	1a924 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x104>  // b.plast
   1a8e4:	7100441f 	cmp	w0, #0x11
   1a8e8:	54000280 	b.eq	1a938 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x118>  // b.none
   1a8ec:	aa1303e3 	mov	x3, x19
   1a8f0:	17ffffe2 	b	1a878 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x58>
   1a8f4:	b40000e2 	cbz	x2, 1a910 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0xf0>
   1a8f8:	f94006a1 	ldr	x1, [x21, #8]
   1a8fc:	91000860 	add	x0, x3, #0x2
   1a900:	f9001fe3 	str	x3, [sp, #56]
   1a904:	97ffa047 	bl	2a20 <memcmp@plt>
   1a908:	f9401fe3 	ldr	x3, [sp, #56]
   1a90c:	35fffd80 	cbnz	w0, 1a8bc <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x9c>
   1a910:	a9425bf5 	ldp	x21, x22, [sp, #32]
   1a914:	aa0303e0 	mov	x0, x3
   1a918:	a94153f3 	ldp	x19, x20, [sp, #16]
   1a91c:	a8c47bfd 	ldp	x29, x30, [sp], #64
   1a920:	d65f03c0 	ret
   1a924:	aa1303e0 	mov	x0, x19
   1a928:	97ffa01e 	bl	29a0 <strlen@plt>
   1a92c:	91000403 	add	x3, x0, #0x1
   1a930:	8b030263 	add	x3, x19, x3
   1a934:	17ffffd1 	b	1a878 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x58>
   1a938:	b8401060 	ldur	w0, [x3, #1]
   1a93c:	34000140 	cbz	w0, 1a964 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x144>
   1a940:	52800002 	mov	w2, #0x0                   	// #0
   1a944:	2a0203e0 	mov	w0, w2
   1a948:	11000442 	add	w2, w2, #0x1
   1a94c:	b8625a63 	ldr	w3, [x19, w2, uxtw #2]
   1a950:	35ffffa3 	cbnz	w3, 1a944 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x124>
   1a954:	11000803 	add	w3, w0, #0x2
   1a958:	d37ef463 	lsl	x3, x3, #2
   1a95c:	8b030263 	add	x3, x19, x3
   1a960:	17ffffc6 	b	1a878 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x58>
   1a964:	d2800083 	mov	x3, #0x4                   	// #4
   1a968:	8b030263 	add	x3, x19, x3
   1a96c:	17ffffc3 	b	1a878 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)+0x58>

000000000001a970 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&) const>:
   1a970:	17ffffac 	b	1a820 <gd::argument::arguments::find(std::basic_string_view<char, std::char_traits<char> > const&)>
   1a974:	d503201f 	nop
   1a978:	d503201f 	nop
   1a97c:	d503201f 	nop

000000000002b9f0 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)>:
   2b9f0:	f9400006 	ldr	x6, [x0]
   2b9f4:	f94000c0 	ldr	x0, [x6]
   2b9f8:	b4000460 	cbz	x0, 2ba84 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x94>
   2b9fc:	910060c3 	add	x3, x6, #0x18
   2ba00:	b40002c1 	cbz	x1, 2ba58 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x68>
   2ba04:	a9bc7bfd 	stp	x29, x30, [sp, #-64]!
   2ba08:	91006000 	add	x0, x0, #0x18
   2ba0c:	8b0000c6 	add	x6, x6, x0
   2ba10:	910003fd 	mov	x29, sp
   2ba14:	f9000bf3 	str	x19, [sp, #16]
   2ba18:	aa0203f3 	mov	x19, x2
   2ba1c:	aa0103e2 	mov	x2, x1
   2ba20:	b9400064 	ldr	w4, [x3]
   2ba24:	53187c80 	lsr	w0, w4, #24
   2ba28:	7100501f 	cmp	w0, #0x14
   2ba2c:	54000320 	b.eq	2ba90 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xa0>  // b.none
   2ba30:	92405c84 	and	x4, x4, #0xffffff
   2ba34:	91001084 	add	x4, x4, #0x4
   2ba38:	8b040063 	add	x3, x3, x4
   2ba3c:	eb06007f 	cmp	x3, x6
   2ba40:	54ffff03 	b.cc	2ba20 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x30>  // b.lo, b.ul, b.last
   2ba44:	d2800003 	mov	x3, #0x0                   	// #0
   2ba48:	f9400bf3 	ldr	x19, [sp, #16]
   2ba4c:	aa0303e0 	mov	x0, x3
   2ba50:	a8c47bfd 	ldp	x29, x30, [sp], #64
   2ba54:	d65f03c0 	ret
   2ba58:	91006000 	add	x0, x0, #0x18
   2ba5c:	8b0000c6 	add	x6, x6, x0
   2ba60:	b9400060 	ldr	w0, [x3]
   2ba64:	53187c01 	lsr	w1, w0, #24
   2ba68:	7100503f 	cmp	w1, #0x14
   2ba6c:	540002a0 	b.eq	2bac0 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xd0>  // b.none
   2ba70:	92405c00 	and	x0, x0, #0xffffff
   2ba74:	91001000 	add	x0, x0, #0x4
   2ba78:	8b000063 	add	x3, x3, x0
   2ba7c:	eb06007f 	cmp	x3, x6
   2ba80:	54ffff03 	b.cc	2ba60 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x70>  // b.lo, b.ul, b.last
   2ba84:	d2800003 	mov	x3, #0x0                   	// #0
   2ba88:	aa0303e0 	mov	x0, x3
   2ba8c:	d65f03c0 	ret
   2ba90:	92405c80 	and	x0, x4, #0xffffff
   2ba94:	12005c85 	and	w5, w4, #0xffffff
   2ba98:	eb00005f 	cmp	x2, x0
   2ba9c:	54000260 	b.eq	2bae8 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xf8>  // b.none
   2baa0:	11000ca0 	add	w0, w5, #0x3
   2baa4:	f240049f 	tst	x4, #0x3
   2baa8:	121e7400 	and	w0, w0, #0xfffffffc
   2baac:	1a851005 	csel	w5, w0, w5, ne	// ne = any
   2bab0:	110010a5 	add	w5, w5, #0x4
   2bab4:	8b050063 	add	x3, x3, x5
   2bab8:	b9400064 	ldr	w4, [x3]
   2babc:	17ffffdd 	b	2ba30 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x40>
   2bac0:	72005c01 	ands	w1, w0, #0xffffff
   2bac4:	54fffe20 	b.eq	2ba88 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x98>  // b.none
   2bac8:	11000c22 	add	w2, w1, #0x3
   2bacc:	f240041f 	tst	x0, #0x3
   2bad0:	121e7440 	and	w0, w2, #0xfffffffc
   2bad4:	1a811001 	csel	w1, w0, w1, ne	// ne = any
   2bad8:	11001021 	add	w1, w1, #0x4
   2badc:	8b214063 	add	x3, x3, w1, uxtw
   2bae0:	b9400060 	ldr	w0, [x3]
   2bae4:	17ffffe3 	b	2ba70 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x80>
   2bae8:	91001060 	add	x0, x3, #0x4
   2baec:	aa1303e1 	mov	x1, x19
   2baf0:	a9020be3 	stp	x3, x2, [sp, #32]
   2baf4:	290617e4 	stp	w4, w5, [sp, #48]
   2baf8:	f9001fe6 	str	x6, [sp, #56]
   2bafc:	97ff5bc9 	bl	2a20 <memcmp@plt>
   2bb00:	f94013e3 	ldr	x3, [sp, #32]
   2bb04:	34fffa20 	cbz	w0, 2ba48 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0x58>
   2bb08:	f94017e2 	ldr	x2, [sp, #40]
   2bb0c:	f9401fe6 	ldr	x6, [sp, #56]
   2bb10:	294617e4 	ldp	w4, w5, [sp, #48]
   2bb14:	17ffffe3 	b	2baa0 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)+0xb0>
   2bb18:	d503201f 	nop
   2bb1c:	d503201f 	nop

000000000002bb20 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >) const>:
   2bb20:	17ffffb4 	b	2b9f0 <gd::argument::shared::arguments::find(std::basic_string_view<char, std::char_traits<char> >)>

