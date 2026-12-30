PART='thirty-eight'; TITLE='Look ahead'; SUB='Chapter 38: buy and build before the order comes in'; HAT='Your hat: planner'
ENDLINE='Tutorial, part thirty-eight: look ahead'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_forecast','What will you sell?','Planning proposals > Demand forecasts','S.forecast.start+0.5','S.run.start-0.1',center=True),
 P('o_run','Before anyone ordered','Run planning','S.run.start+0.5','S.supplier.start-0.1',center=True),
 P('o_supplier','Who delivers the motors?','Preferred supplier: 14 days','S.supplier.start+0.5','S.again.start-0.1',center=True),
 P('o_again','A real date to order by','almost three weeks earlier','S.again.start+0.5','S.closed.start-0.1',center=True),
 P('o_closed','Voltaic closes for a week','Add closure','S.closed.start+0.5','S.earlier.start-0.1',center=True),
 P('o_earlier','Around the closed week','order a week earlier','S.earlier.start+0.5','S.order.start-0.1',center=True),
 P('o_order','Nothing counts twice','5 ordered, 15 still expected','S.order.start+0.5','S.automatic.start-0.1',center=True),
 P('o_automatic','Every morning by itself','Automatic planning','S.automatic.start+0.5','S.close.start-0.1',center=True),
 P('o_close','You are ahead','the whole company at work','S.close.start','endIn+0.4',center=True),
]
