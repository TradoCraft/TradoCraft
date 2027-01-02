PART='forty-four'; TITLE='Write it once'; SUB='Chapter 44: an answer for every customer who asks'; HAT='Your hat: helpdesk agent'
ENDLINE='Tutorial, part forty-four: write it once'; NEXT='Next: who still has to pay?'
ITEMS=[
 P('o_open','Knowledge base','Service > Knowledge base > New article','S.open.start+0.5','S.write.start-0.1',center=True),
 P('o_write','The answer','three simple checks','S.write.start+0.5','S.translate.start-0.1',center=True),
 P('o_translate','A second language','still one article','S.translate.start+0.5','S.publish.start-0.1',center=True),
 P('o_publish','Publish','now the helpdesk can use it','S.publish.start+0.5','S.insert.start-0.1',center=True),
 P('o_insert','Suggested articles','found by the words of the mail','S.insert.start+0.5','S.send.start-0.1',center=True),
 P('o_send','Not typed again','and sent in a moment','S.send.start+0.5','S.next.start-0.1',center=True),
 P('o_next','A week later','the same problem, in Dutch','S.next.start+0.5','S.again.start-0.1',center=True),
 P('o_again','The same article','in the language of the customer','S.again.start+0.5','S.done.start-0.1',center=True),
 P('o_done','Written once','used every time','S.done.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Next: who still has to pay?','two customers are late','S.close.start','endIn+0.4',center=True),
]
