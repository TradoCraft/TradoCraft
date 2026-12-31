PART='forty-one'; TITLE='Will they buy?'; SUB='Chapter 41: a possible sale, before the quotation'; HAT='Your hat: sales'
ENDLINE='Tutorial, part forty-one: will they buy?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_open','Open the board','Sales > Opportunities > Board','S.open.start+0.5','S.add.start-0.1',center=True),
 P('o_add','A new opportunity','Conveyors for the second hall, 29,000 euros','S.add.start+0.5','S.weight.start-0.1',center=True),
 P('o_weight','What it counts for','10% of 29,000 is 2,900 euros','S.weight.start+0.5','S.call.start-0.1',center=True),
 P('o_call','Do not forget to call','Schedule activity','S.call.start+0.5','S.called.start-0.1',center=True),
 P('o_called','Write down what they said','Twenty, in two months','S.called.start+0.5','S.qualify.start-0.1',center=True),
 P('o_qualify','A real plan','drag the card to qualified','S.qualify.start+0.5','S.quote.start-0.1',center=True),
 P('o_quote','Make the quotation','New quotation, on the card','S.quote.start+0.5','S.proposal.start-0.1',center=True),
 P('o_proposal','It moved by itself','from qualified to proposal: 50%','S.proposal.start+0.5','S.lost.start-0.1',center=True),
 P('o_lost','Lost, and why','Chose a cheaper supplier','S.lost.start+0.5','S.accept.start-0.1',center=True),
 P('o_accept','They say yes','Mark as sent, then Accepted','S.accept.start+0.5','S.won.start-0.1',center=True),
 P('o_won','Won!','100% of 29,000 euros','S.won.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole company at work','from the first idea to the last bolt','S.close.start','endIn+0.4',center=True),
]
