PART='twenty-nine'; TITLE='Saying sorry with a credit note'; SUB='Chapter 29: 200 euros back for a lost day'; HAT='Your hat: finance'
ENDLINE='Tutorial, part twenty-nine: saying sorry with a credit note'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_open','The paid invoice','posted, so it stays as it is','S.open.start+0.5','S.draft.start-0.1',center=True),
 P('o_draft','New credit note','200 euros, with a reason','S.draft.start+0.3','S.draft.start+3.5',center=True),
 P('o_post','Post document','a number, and in the books','S.post.start+0.5','S.owed.start-0.1',center=True),
 P('o_owed','Aged balances','Brightwheel: minus 200 euros','S.owed.start+0.5','S.settle.start-0.1',center=True),
 P('o_settle','Settle it','next invoice, or your bank','S.settle.start+0.3','S.close.start-0.1',center=True),
 P('o_close','The whole story','from the first e-mail to a customer who comes back','S.close.start','endIn+0.4',center=True),
]
