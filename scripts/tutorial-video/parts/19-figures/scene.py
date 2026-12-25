PART='nineteen'; TITLE='Reading the figures'; SUB='Chapter 19: profit, balance sheet and cash flow'; HAT='Your hat: owner'
ENDLINE='Tutorial, part nineteen: reading the figures'; NEXT='You have followed one order, from e-mail to figures'
ITEMS=[
 P('o_pl','Profit and loss','revenue · cost of sales · margin','S.profit.start+0.5','S.behind.start-0.1',center=True),
 P('o_led','Behind the amount','every entry · every document','S.behind.start+0.3','S.balance.start-0.1',center=True),
 P('o_bal','Balance sheet','what you own = where it came from','S.balance.start+0.5','S.cash.start-0.1',center=True),
 P('o_cash','Cash flow','from result to bank account','S.cash.start+0.5','S.aged.start-0.1',center=True),
 P('o_aged','Aged balances','not due · 30 · 60 · 90 days','S.aged.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The figures','earned · owned · owed · spent','S.close.start','endIn+0.4',center=True),
]
