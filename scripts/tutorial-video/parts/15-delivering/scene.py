PART='fifteen'; TITLE='Delivering and invoicing'; SUB='Chapter 15: reserve, ship and invoice an order'; HAT='Your hats: warehouse and accountant'
ENDLINE='Tutorial, part fifteen: delivering and invoicing'; NEXT='Next: starting the books'
ITEMS=[
 P('o_res','Reserve','ten conveyors kept for Brightwheel','S.reserve.start+0.5','S.plan.start-0.1',center=True),
 P('o_plan','Picking list','what · how many · from where','S.plan.start+0.5','S.ship.start-0.1',center=True),
 P('o_ship','Ship','stock down · order shipped','S.ship.start+0.3','S.turnover.start-0.1',center=True),
 P('o_turn','Counts toward rebate turnover','once per product','S.turnover.start+0.5','S.draft.start-0.1',center=True),
 P('o_draft','New customer invoice','from the shipped delivery','S.draft.start+0.5','S.post.start-0.1',center=True),
 P('o_post','Post document','number · payment reference','S.post.start+0.3','S.close.start-0.1',center=True),
 P('o_close','One order','reserve · ship · invoice','S.close.start','endIn+0.4',center=True),
]
