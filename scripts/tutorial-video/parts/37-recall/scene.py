PART='thirty-seven'; TITLE='Call back a bad lot'; SUB='Chapter 37: reach every customer who has it'; HAT='Your hat: warehouse'
ENDLINE='Tutorial, part thirty-seven: call back a bad lot'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_goods','Find the lot','Stock > Lots','S.goods.start+0.5','S.block.start-0.1',center=True),
 P('o_block','Stop it first','Block, with a reason','S.block.start+0.5','S.trace.start-0.1',center=True),
 P('o_trace','Who has the others?','Trace','S.trace.start+0.5','S.call.start-0.1',center=True),
 P('o_call','Call them back','one list of customers','S.call.start+0.5','S.phone.start-0.1',center=True),
 P('o_phone','Alpha is on the phone','note, then Dealt with','S.phone.start+0.5','S.write.start-0.1',center=True),
 P('o_write','A mail to the others','{{goods}} = what they received','S.write.start+0.5','S.send.start-0.1',center=True),
 P('o_send','Read it, then send it','Confirm mailing','S.send.start+0.5','S.finish.start-0.1',center=True),
 P('o_finish','Everybody was reached','Close the recall','S.finish.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Nobody was forgotten','the whole company at work','S.close.start','endIn+0.4',center=True),
]
