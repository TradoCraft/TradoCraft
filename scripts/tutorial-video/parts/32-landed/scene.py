PART='thirty-two'; TITLE='What did it really cost?'; SUB='Chapter 32: the transport belongs to the price of your goods'; HAT='Your hat: purchasing'
ENDLINE='Tutorial, part thirty-two: what did it really cost?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_invoice','A bill for the transport','180 euros','S.invoice.start+0.5','S.approve.start-0.1',center=True),
 P('o_approve','Approve it','with a reason','S.approve.start+0.5','S.choose.start-0.1',center=True),
 P('o_choose','Spread over receipts','both deliveries, by quantity','S.choose.start+0.5','S.shares.start-0.1',center=True),
 P('o_shares','Two euros each','180 euros for 90 pieces','S.shares.start+0.5','S.result.start-0.1',center=True),
 P('o_result','A motor costs 122 euros','not 120','S.result.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','from the first e-mail to the last euro of transport','S.close.start','endIn+0.4',center=True),
]
