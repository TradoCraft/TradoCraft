PART='twenty-five'; TITLE='A plan for the money'; SUB='Chapter 25: a budget, and an order that goes over it'; HAT='Your hat: accountant'
ENDLINE='Tutorial, part twenty-five: a plan for the money'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_centre','Cost centre','who spends the money','S.centre.start+0.5','S.budget.start-0.1',center=True),
 P('o_budget','New budget','one plan for the year','S.budget.start+0.5','S.lines.start-0.1',center=True),
 P('o_lines','Two lines','machine €2,400 · workshop €500','S.lines.start+0.5','S.compare.start-0.1',center=True),
 P('o_compare','Budget against actual','€200 of €2,400','S.compare.start+0.5','S.order.start-0.1',center=True),
 P('o_order','New purchase order','15 drives × €46 = €690','S.order.start+0.5','S.warning.start-0.1',center=True),
 P('o_warning','Over the budget','€690 − €500 = €190 too much','S.warning.start+0.5','S.copy.start-0.1',center=True),
 P('o_copy','Copy the budget','the first plan stays','S.copy.start+0.5','S.raise.start-0.1',center=True),
 P('o_raise','A second plan','workshop: €1,000','S.raise.start+0.5','S.buy.start-0.1',center=True),
 P('o_buy','Approved','no question this time','S.buy.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','sell · build · deliver · plan','S.close.start','endIn+0.4',center=True),
]
