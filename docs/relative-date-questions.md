# Relative-date questions

| # | Case | Examples | What to extract |
|---:|---|---|---|
| 1 | Fixed relative day | `today`, `yesterday`, `tomorrow`, `day after tomorrow` | Signed day offset from today |
| 2 | Offset from today, quantity in digits | `in 3 days`, `2 weeks ago` | Quantity, unit, direction |
| 3 | Offset from today, quantity in words | `in three days`, `two weeks ago` | Quantity, unit, direction |
| 4 | Weekday without a qualifier | `Monday`, `on Friday` | Weekday |
| 5 | Weekday with a relative qualifier | `this Monday`, `next Monday`, `last Friday` | Weekday and qualifier |
| 6 | Relative calendar period | `this week`, `next month`, `last year` | Period type and offset |
| 7 | Relative weekend | `this weekend`, `next weekend` | Weekend offset |
| 8 | Boundary of a relative period | `start of next month`, `end of this year` | Period and start or end |
| 9 | Day of month in digits within a relative period | `the 15th of next month` | Day number and month reference |
| 10 | Day of month in words within a relative period | `the fifteenth of next month` | Day number and month reference |
| 11 | Weekday within a relative period | `Monday of next week` | Weekday and period |
| 12 | Ordinal weekday in digits within a relative period | `the 2nd Monday of next month` | Ordinal, weekday, and period |
| 13 | Ordinal weekday in words within a relative period | `the second Monday of next month` | Ordinal, weekday, and period |
| 14 | Weekday counted from the end of a relative period | `the last Friday of next month` | Weekday, position from the end, and period |
| 15 | Offset from an explicit anchor, quantity in digits | `2 days after surgery`, `3 days before December 15` | Quantity, unit, direction, and anchor |
| 16 | Offset from an explicit anchor, quantity in words | `two days after surgery`, `a week from tomorrow` | Quantity, unit, direction, and anchor |
| 17 | Day relative to an earlier mention | `the next day`, `the previous day`, `that day` | Day offset and referenced mention |
| 18 | Weekday tied to an earlier mention | `that Friday` | Weekday and referenced period |
| 19 | Open bound tied to an anchor | `before the appointment`, `after my results come back` | Bound direction and anchor |
| 20 | Bounded window, quantity in digits | `within 3 days`, `in the next 2 weeks` | Quantity, unit, and window anchor |
| 21 | Bounded window, quantity in words | `within three days`, `in the next two weeks` | Quantity, unit, and window anchor |
| 22 | Range with two endpoints | `from tomorrow through Friday` | Start, end, and any explicit inclusivity |
| 23 | Weekday recurrence | `every Monday`, `every other Friday` | Weekday and repeat interval |
| 24 | Interval recurrence | `every 3 days`, `every two weeks` | Quantity and unit |
| 25 | Earliest available date | `next available Monday`, `as soon as possible` | Earliest-availability constraint and any weekday |
| 26 | Vague timing without a period | `soon`, `sometime later` | Approximate timing |
| 27 | Approximate quantity | `in a few days`, `a couple of weeks ago` | Approximate quantity, unit, and direction |
| 28 | Approximate position within a period | `early next week`, `later this month` | Approximate position and period |
