# speed/recapture: the line, written before the run

One exact change on v0.3.4 (65e0d3b8): c168b7b8, a capture that takes back is one step with the move before it. Bench 968910 before
and after. Known: as a switch inside one program that held another change as well, on 4b330414, -0.37 +/- 0.03% of the time a node on
six x86 machines, every processor between -0.32 and -0.44%. The commit itself was not timed, and ARM was not.

**It goes in if the mean saving is 0.3% or more, with its whole 95% range above 0.**

- Read once, when all runners are done, by `turns/read.py`, which says yes or no by this line: `back` against `off`, each the mean of
  three programs with three profiles.
- The mean is over all seats of the x86 runners, both kinds of build, weighed by time. The margin is the widest of three: seats,
  orders of the functions, runners (each has other profiles).
- Whether a kind of processor (a model as `lscpu` names it, ARM among them) is slower with its whole 95% range is said beside it. On
  ARM that would keep the change out there.
- The control is `off1` against `off2` and `off3`. If its whole range lies on one side of 0, the saving has to be larger than the far
  end of that range, with its whole range too.
- A runner that is missing is named and left out. Without ARM the x86 runners are read all the same, and ARM stays open.
