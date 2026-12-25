PART='twelve'; TITLE='From change to production'; SUB='Chapter 12: a revision, an order and production'; HAT='Your hats: sales and production'
ENDLINE='Tutorial, part twelve: change, order, production'; NEXT='Next: working a helpdesk ticket'
ITEMS=[
 P('o_mail','Sent means frozen','a change needs a new revision','S.mail.start+0.5','S.revise.start-0.1',center=True),
 P('o_rev','New revision','keep agreed prices','S.revise.start+0.3','S.edit.start-0.1',center=True),
 P('o_edit','10 instead of 8','€ 14.500,00','S.edit.start+0.3','S.send.start-0.1',center=True),
 P('o_send','Sent, then accepted','','S.send.start+0.3','S.convert.start-0.1',center=True),
 P('o_conv','Convert to order','customer reference TUT-PO-1','S.convert.start+0.3','S.confirm.start-0.1',center=True),
 P('o_conf','Order confirmation','confirmed on behalf of the customer','S.confirm.start+0.3','S.release.start-0.1',center=True),
 P('o_rel','Production › To release','the confirmed order line','S.release.start+0.5','S.start.start-0.1',center=True),
 P('o_start','Start, then Complete','Put into: MAIN','S.start.start+0.3','S.extra.start-0.1',center=True),
 P('o_extra','Build for stock','4 extra, without an order','S.extra.start+0.3','S.close.start-0.1',center=True),
 P('o_close','One change','revision → order → production → stock','S.close.start','endIn+0.4',center=True),
]
