PART='thirty-four'; TITLE='The shelf is almost empty'; SUB='Chapter 34: fill a picking location before it runs out'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part thirty-four: the shelf is almost empty'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_shelf','A shelf close by','P-01, near production','S.shelf.start+0.5','S.picking.start-0.1',center=True),
 P('o_picking','A place to pick from','type: Picking','S.picking.start+0.5','S.level.start-0.1',center=True),
 P('o_level','At least 4, at most 10','minimum and maximum','S.level.start+0.5','S.list.start-0.1',center=True),
 P('o_list','What has to be filled?','Stock > Fill picking locations','S.list.start+0.5','S.goods.start-0.1',center=True),
 P('o_goods','Take the motors','from M-01 to P-01','S.goods.start+0.5','S.fill.start-0.1',center=True),
 P('o_fill','Fill the shelf','scan it, and the move is booked','S.fill.start+0.5','S.stock.start-0.1',center=True),
 P('o_stock','Close at hand','10 motors in P-01','S.stock.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Never an empty shelf','one look at the list a day','S.close.start','endIn+0.4',center=True),
]
