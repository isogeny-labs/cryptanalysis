# Run with gap -q -b -T positive.g. Require the final completion marker.
WildRows := function()
    local rows, data, g, q, d, m, e, l, n;
    rows := [];
    for data in [[4,3,3,4],[5,3,1,2],[6,3,1,2],[6,3,7,8],
                 [7,3,1,2],[7,3,3,4],[7,3,9,2],[4,9,15,16]] do
        g:=data[1]; q:=data[2]; d:=data[3];
        for m in DivisorsInt(data[4]) do
            for e in [1..q*m*(2*g-1)] do
                if e mod 3=0 or d*e<=q*m then continue; fi;
                l:=(2*g-2)*e/(d*e-q*m);
                if not IsInt(l) or l mod 5<>0 then continue; fi;
                n:=l*q*m;
                if n>=45 and n mod e=0 then Add(rows,[g,q,d,m,e,l,n]); fi;
            od;
        od;
    od;
    # Boundary with two tame orbits of order two.
    Add(rows,[6,3,1,2,[2,2],10,60]);
    return rows;
end;;

CheckThree := function()
    local rows, orders, n, j, g, s, k, a, hits, count;
    rows:=WildRows();
    for j in rows do Print("row ",j,"\n"); od;
    orders:=Set(rows,t->t[7]);
    if not 1440 in orders or not 720 in orders then Error("check reduction"); fi;
    RemoveSet(orders,1440);
    hits:=[];
    for n in orders do
        count:=0;
        for j in [1..NrSmallGroups(n)] do
            g:=SmallGroup(n,j);
            s:=SylowSubgroup(g,3);
            k:=Index(g,Normalizer(g,s));
            if k mod 5<>0 then continue; fi;
            if n mod 9=0 then
                if k<>10 then continue; fi;
                if n>=360 and Size(Core(g,Normalizer(g,s)))>2 then continue; fi;
            fi;
            count:=count+1;
            a:=AutomorphismGroup(g);
            if ForAny(ConjugacyClasses(a),c->Order(Representative(c)) mod 15=0) then
                Add(hits,[n,j]);
                Print("hit ",[n,j]," ",StructureDescription(g),"\n");
                if not (IsAbelian(Centre(g)) and Size(Centre(g)) in [4,7]
                    and IdGroup(DerivedSubgroup(g))=[60,5]
                    and Size(Centre(g))*60=n) then Error("inspect hit"); fi;
            fi;
        od;
        Print("order ",n," groups ",NrSmallGroups(n)," tested ",count,"\n");
    od;
    if hits<>[[240,190],[420,13]] then Error("check hits"); fi;
    Print("check complete\n");
end;;
CheckThree();
QUIT;
