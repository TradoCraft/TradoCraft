PART='forty'; TITLE='A full bench'; SUB='Chapter 40: more work than fits in a day'; HAT='Your hat: production planner'
ENDLINE='Tutorial, part forty: a full bench'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_orders','Two orders for one Monday','5 conveyors and 2 conveyors','S.orders.start+0.5','S.open.start-0.1',center=True),
 P('o_open','Open the board','Production > Capacity > Work-centre board','S.open.start+0.5','S.full.start-0.1',center=True),
 P('o_full','Too much for one day','645 minutes in a day of 480','S.full.start+0.5','S.list.start-0.1',center=True),
 P('o_list','The work of that day','the numbered list next to the bench','S.list.start+0.5','S.slot.start-0.1',center=True),
 P('o_slot','Find a free slot','Not before that Monday','S.slot.start+0.5','S.move.start-0.1',center=True),
 P('o_move','Move here','to the second bench','S.move.start+0.5','S.queue.start-0.1',center=True),
 P('o_queue','What is done first?','drag it to its place','S.queue.start+0.5','S.board.start-0.1',center=True),
 P('o_board','The day fits','465 minutes in a day of 480','S.board.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Everybody knows what comes first','and no bench is too full','S.close.start','endIn+0.4',center=True),
]
