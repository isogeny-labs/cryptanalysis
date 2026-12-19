# GAP 4.14, SmallGrp. Run with gap -q -b -T tame.g and check the final line.
Signatures35 := function(left, divisors, start)
    local out, i, e, tail;
    if left = 0 then return [[]]; fi;
    if left < 1/2 then return []; fi;
    out := [];
    for i in [start..Length(divisors)] do
        e := divisors[i];
        for tail in Signatures35(left-1+1/e, divisors, i) do
            Add(out, Concatenation([e],tail));
        od;
    od;
    return out;
end;;

# The images of inertia generators must generate the abelianization
# with product one. Allow all elements of the indicated order.
CheckAbelian35 := function(g, sigs)
    local q, b, reps, orders, images, s;
    q := NaturalHomomorphismByNormalSubgroup(g, DerivedSubgroup(g));
    b := Image(q);
    reps := List(ConjugacyClasses(g), Representative);
    orders := Set(reps, Order);
    for s in sigs do
        if IsSubset(orders, Set(s)) then
            images := List(s, i -> Set(Filtered(reps,t->Order(t)=i),t->Image(q,t)));
            if ForAny(Cartesian(images), l -> Product(l)=One(b)
                and Size(Subgroup(b,l))=Size(b)) then return true; fi;
        fi;
    od;
    return false;
end;;

# A normalizer element acting nontrivially on both prime factors.
MovesBoth35 := function(g)
    local c,x;
    for c in ConjugacyClasses(g) do
        x := Representative(c);
        if Order(x)=15 and ForAny(Elements(g),
            t -> x^t in Group(x) and (x^3)^t<>x^3 and (x^5)^t<>x^5)
            then return true; fi;
    od;
    return false;
end;;

Audit35 := function()
    local n,j,h,sigs,g,counts,a,remaining,ids;
    remaining := [];
    ids := [];
    Print("order signatures groups nonnilpotent abelian-test aut-test left\n");
    for n in [45,60..495] do
        sigs := [];
        for h in [4..7] do
            if n <= 84*(h-1) then
                Append(sigs, Signatures35(2+(2*h-2)/n,
                    Difference(DivisorsInt(n),[1]),1));
            fi;
        od;
        if sigs=[] then continue; fi;
        counts := [0,0,0,0];
        for j in [1..NrSmallGroups(n)] do
            g := SmallGroup(n,j);
            if IsNilpotentGroup(g) then continue; fi;
            counts[1] := counts[1]+1;
            if not CheckAbelian35(g,sigs) then continue; fi;
            counts[2] := counts[2]+1;
            a := AutomorphismGroup(g);
            if not ForAny(ConjugacyClasses(a),
                c -> Order(Representative(c)) mod 15=0) then continue; fi;
            counts[3] := counts[3]+1;
            Add(ids,[n,j]);
            if MovesBoth35(g) then continue; fi;
            counts[4] := counts[4]+1;
            Add(remaining,[n,j]);
        od;
        Print(n," ",Length(sigs)," ",NrSmallGroups(n)," ",counts,"\n");
    od;
    for j in ids do Print("candidate ",j,"\n"); od;
    Print("remaining ",remaining,"\n");
    if ids<>[[60,3],[60,7],[60,8],[60,12],[120,11],[120,12],[120,30],[120,38],[240,106]]
        or remaining<>[] then Error("inspect results"); fi;
    Print("audit complete\n");
end;;
Audit35();
QUIT;
