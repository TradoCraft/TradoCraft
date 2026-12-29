PART='thirty-five'; TITLE='On its way'; SUB='Chapter 35: send goods to the other warehouse'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part thirty-five: on its way'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_create','From MAIN to TUT','Stock > Transfers between warehouses','S.create.start+0.5','S.goods.start-0.1',center=True),
 P('o_goods','Six motors','Add goods','S.goods.start+0.5','S.send.start-0.1',center=True),
 P('o_send','The van leaves','Send','S.send.start+0.5','S.underway.start-0.1',center=True),
 P('o_underway','Neither here nor there','On its way: 6','S.underway.start+0.5','S.part.start-0.1',center=True),
 P('o_part','Only five in the box','receive what you counted','S.part.start+0.5','S.rest.start-0.1',center=True),
 P('o_rest','The last one','Everything arrived','S.rest.start+0.5','S.stock.start-0.1',center=True),
 P('o_stock','Safely there','6 motors in TUT','S.stock.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Nothing lost on the way','on its way is a place too','S.close.start','endIn+0.4',center=True),
]
