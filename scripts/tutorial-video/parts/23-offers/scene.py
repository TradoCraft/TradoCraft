PART='twenty-three'; TITLE='Buying at the right price'; SUB='Chapter 23: prices per quantity and per date'; HAT='Your hat: buyer'
ENDLINE='Tutorial, part twenty-three: buying at the right price'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_product','A second supplier','the same drive · another offer','S.product.start+0.5','S.breaks.start-0.1',center=True),
 P('o_breaks','Prices by date','from 1: €46 · from 25: €41','S.breaks.start+0.5','S.later.start-0.1',center=True),
 P('o_later','Planned','starts by itself on its date','S.later.start+0.5','S.order.start-0.1',center=True),
 P('o_order','New purchase order','25 drives · €41 each','S.order.start+0.5','S.read.start-0.1',center=True),
 P('o_read','The right price','24 × €46 = €1,104 · 25 × €41 = €1,025','S.read.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','sell · build · deliver · buy','S.close.start','endIn+0.4',center=True),
]
