CheckSylowSeven := function(n)
    local j, g, matches;
    matches := [];
    for j in [1..NrSmallGroups(n)] do
        g := SmallGroup(n,j);
        if Index(g,Normalizer(g,SylowSubgroup(g,7)))=15 then
            Add(matches,j);
        fi;
    od;
    Print(n," groups ",NrSmallGroups(n)," matches ",matches,"\n");
    if matches<>[] then Error("unexpected Sylow count"); fi;
end;;
Perform([210,315,630],CheckSylowSeven);
Print("check complete\n");
QUIT;
