# speed/from-blood: the line, written before the run

Exact changes on 4b330414, bench 1270577 before and after. `both`: 4095ff97, then 00531946. `whole`: 0521a4c5 on top of them
(new layout, same tree). Known of `both`: Zen 3 only, -0.34 +/- 0.11% of the time a node in whole games without a profile,
-0.49 +/- 0.05 and -0.13 +/- 0.03% with two profiles. `whole` was not timed on any of these runners' processors.

**`both` goes in if the mean saving is above 0 with its whole 95% range, and no kind of processor is slower beyond its margin.**

**`whole` goes in when it is exact, unless it is slower than `both` by 0.5% or more with its whole 95% range above 0.** Then the
new layout has to become cheaper first. If `both` falls, both of its commits stay out, and the new layout is wanted without them.

- Read once, when all runners are done, by `turns/read.py`, which says yes or no by this line. `both` is read against `off`,
  `whole` against `both`.
- The mean is over all seats of the x86 runners, both kinds of build, weighed by time. The margin is the widest of three: seats,
  orders of the functions, runners (each has a profile of its own). `whole` is asked on ARM by itself as well.
- A kind of processor is a model as `lscpu` names it, ARM among them. It is slower beyond its margin if the whole 95% range of
  its own seats lies above 0.
- `again` is `off` against itself with another profile and other orders, the control. If its whole range lies on one side of 0,
  the saving of `both` has to be larger than the far end of that range, with its whole range too.
- A runner that is missing is named and left out. Without ARM the x86 runners are read all the same, and ARM stays open.
