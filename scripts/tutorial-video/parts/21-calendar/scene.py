PART='twenty-one'; TITLE='The calendar'; SUB='Chapter 21: a meeting from a ticket, with a room'; HAT='Your hat: helpdesk'
ENDLINE='Tutorial, part twenty-one: the calendar'; NEXT='Next: buying at the right price'
ITEMS=[
 P('o_room','Rooms and resources','a room · a van · a projector','S.room.start+0.5','S.plan.start-0.1',center=True),
 P('o_plan','Plan meeting','from the ticket it is about','S.plan.start+0.5','S.time.start-0.1',left=True),
 P('o_time','Find a time','you · your colleague · the room','S.time.start+0.5','S.look.start-0.1',left=True),
 P('o_look','In the calendar','invited · accepted · declined','S.look.start+0.5','S.move.start-0.1',center=True),
 P('o_move','Change','everybody invited is told','S.move.start+0.5','S.people.start-0.1',left=True),
 P('o_people','People','calendars of colleagues in one view','S.people.start+0.5','S.close.start-0.1',center=True),
 P('o_close','One meeting','people · room · ticket','S.close.start','endIn+0.4',center=True),
]
