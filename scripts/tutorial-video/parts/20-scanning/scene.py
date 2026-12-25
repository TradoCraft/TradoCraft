PART='twenty'; TITLE='Scanning in the warehouse'; SUB='Chapter 20: count, pick, pack and ship with a scanner'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part twenty: scanning in the warehouse'; NEXT='Next: the calendar'
ITEMS=[
 P('o_barcode','Add a barcode','scan it · or type it and press Enter','S.barcode.start+0.5','S.count.start-0.1',center=True),
 P('o_count','Stock count','one product · or the whole warehouse','S.count.start+0.5','S.scan.start-0.1',center=True),
 P('o_scan','Count','expected 5 · counted 4','S.scan.start+0.5','S.order.start-0.1',center=True),
 P('o_order','Repeat order','two more conveyors for Brightwheel','S.order.start+0.5','S.list.start-0.1',center=True),
 P('o_list','Plan picking','one walk · many deliveries','S.list.start+0.5','S.pick.start-0.1',center=True),
 P('o_pick','Pick list','location · product · quantity','S.pick.start+0.5','S.pack.start-0.1',center=True),
 P('o_pack','Pack','what is in which box','S.pack.start+0.5','S.ship.start-0.1',center=True),
 P('o_ship','Ship','stock down · order shipped','S.ship.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Scan it','count · pick · pack · ship','S.close.start','endIn+0.4',center=True),
]
