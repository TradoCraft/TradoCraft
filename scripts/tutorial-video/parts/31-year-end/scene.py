PART='thirty-one'; TITLE='How did the year go?'; SUB='Chapter 31: the profit, and closing the year'; HAT='Your hat: finance'
ENDLINE='Tutorial, part thirty-one: how did the year go?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_open','Fiscal years','twelve months','S.open.start+0.5','S.next.start-0.1',center=True),
 P('o_next','New fiscal year','so that you can go on posting','S.next.start+0.5','S.official.start-0.1',center=True),
 P('o_official','Official ledger','ask your accountant first','S.official.start+0.5','S.year.start-0.1',center=True),
 P('o_year','Close the year','first you see what it will do','S.year.start+0.5','S.result.start-0.1',center=True),
 P('o_result','Your profit','to Retained earnings','S.result.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','from the first e-mail to the profit of the year','S.close.start','endIn+0.4',center=True),
]
