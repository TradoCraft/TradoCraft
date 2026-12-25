PART='twenty'; TITLE='Barcodes and counting'; SUB='Chapter 20: count your stock with a scanner'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part twenty: barcodes and counting'; NEXT='Next: picking, packing and shipping'
ITEMS=[
 P('o_barcode','Add a barcode','scan it · or type it and press Enter','S.barcode.start+0.5','S.count.start-0.1',center=True),
 P('o_count','Stock count','one product · or the whole warehouse','S.count.start+0.5','S.scan.start-0.1',center=True),
 P('o_scan','Count','expected 5 · counted 4','S.scan.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Scan it','barcode · count · right stock','S.close.start','endIn+0.4',center=True),
]
