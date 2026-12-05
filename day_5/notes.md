# notes

what is troublesome to me here is that most of these operations are not
commutative...

I think it would be kind of optimal to have dynamic programming here done... wait nevermind, these operations are so simple it doesn't make sense to make a lookup table of these, ughh

```
[A] : 
n = n + ([A] * 10*n.get10s)
... or...
n = (n*10) + [A] 

[*A] : 
n = n * [*A] 

[A->B] : 
the fuck

[oct] :
n = n.getoct

[bksp] :
n /10 but with 0 handled

```
9*(10*10) + 9*10 + 9 possibilities, but they can be duplicated!
