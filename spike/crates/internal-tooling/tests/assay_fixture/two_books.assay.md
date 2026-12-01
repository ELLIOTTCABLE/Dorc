> assay self-test fixture; it means nothing.

Two books that share no word, a claim naming a word no book line holds, and a book sig spelled
like one of that book's words.

```alloy
one sig carol extends Speaker {}
sig Hum extends Blurb { of: one Shword }
one sig carol__hums_a_drone extends Hum {} { speaker = carol and of = drone }
```

```sh
# low.sh
. ./carol__hums_a_drone.sh

   grind cog
#} grind cog
#= this.cmd = grind
```

```sh
# high.sh
   whirl spindle rotor
#} whirl spindle rotor
#= one sig rotor extends Speaker {}
#= this.cmd = whirl
```
