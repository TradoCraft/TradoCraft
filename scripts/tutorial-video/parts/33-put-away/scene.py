PART='thirty-three'; TITLE='Where do the goods go?'; SUB='Chapter 33: receive the motors and put them in their rack'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part thirty-three: where do the goods go?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_places','A door and a rack','IN and M-01','S.places.start+0.5','S.receiving.start-0.1',center=True),
 P('o_receiving','Goods arrive here','IN is for receiving','S.receiving.start+0.5','S.rule.start-0.1',center=True),
 P('o_rule','Motors go to M-01','a put-away rule','S.rule.start+0.5','S.receive.start-0.1',center=True),
 P('o_receive','The motors are here','TradoCraft chose IN','S.receive.start+0.5','S.list.start-0.1',center=True),
 P('o_list','What still has to be put away?','Stock > Put away','S.list.start+0.5','S.goods.start-0.1',center=True),
 P('o_goods','Scan the motors','where do they go?','S.goods.start+0.5','S.rack.start-0.1',center=True),
 P('o_rack','Scan the rack','and the move is booked','S.rack.start+0.5','S.stock.start-0.1',center=True),
 P('o_stock','Everyone can find them','13 in M-01, 15 in MAIN','S.stock.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Everything in its place','the rule remembers it for you','S.close.start','endIn+0.4',center=True),
]
