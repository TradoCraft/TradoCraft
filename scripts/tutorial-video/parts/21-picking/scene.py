PART='twenty-one'; TITLE='Picking, packing and shipping'; SUB='Chapter 21: two orders in one walk'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part twenty-one: picking, packing and shipping'; NEXT='Next: the calendar'
ITEMS=[
 P('o_orders','Two orders','rollers · bearings and belts','S.orders.start+0.5','S.plan.start-0.1',center=True),
 P('o_plan','Plan picking','two deliveries · one pick list','S.plan.start+0.5','S.place.start-0.1',center=True),
 P('o_place','Scan the place','the right shelf · or a warning','S.place.start+0.5','S.goods.start-0.1',center=True),
 P('o_goods','Scan the goods','one scan per piece · or the button','S.goods.start+0.5','S.short.start-0.1',center=True),
 P('o_short','Less found','deliver later · or look elsewhere','S.short.start+0.5','S.pack.start-0.1',center=True),
 P('o_pack','Pack','what is in which package · weight','S.pack.start+0.5','S.ship.start-0.1',center=True),
 P('o_ship','Ship','tracking number · stock down','S.ship.start+0.5','S.second.start-0.1',center=True),
 P('o_second','The second order','pack · ship','S.second.start+0.5','S.rest.start-0.1',center=True),
 P('o_rest','Partially shipped','1 belt still to deliver','S.rest.start+0.5','S.close.start-0.1',center=True),
 P('o_close','One walk','pick · pack · ship','S.close.start','endIn+0.4',center=True),
]
