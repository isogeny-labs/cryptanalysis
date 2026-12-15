#include "ambient.hpp"

// Output the linear quotient maps A -> A/qA and elementary monomial columns.
int main(int argc,char** argv){
    assert(argc==2);
    string dir=argv[1];
    Algebra a(dir+"/draw7.bin");
    ifstream raw(dir+"/quartics.bin",ios::binary);
    ofstream maps(dir+"/quotients.bin",ios::binary), pool(dir+"/pool.bin",ios::binary);
    for(int t=0;t<13;t++){
        Span s;
        for(auto v:a.products(a.quartic(raw),5))s.insert(v);
        int free_count=0;
        Matrix proj(n);
        for(int i=0;i<n;i++){
            auto &p=s.piv[i];
            if(!p[i])proj[i][free_count++]=1;
            else{
                for(int j=0;j<i;j++)if(p[j])add(proj[i],13-p[j],proj[j]);
                reduce13(proj[i]);
            }
        }
        assert(free_count==n-s.rank && free_count<256);
        maps.put(free_count);
        for(auto &v:proj)emit(maps,v);
    }
    assert(raw.get()==EOF);
    for(int d=0;d<=12;d++)for(auto w:words(3,d)){
        if(d>6){
            auto parent=w;
            parent.pop_back();
            auto &v=a.table[w];
            auto &p=a.table.at(parent);
            for(int i=0;i<n;i++)if(p[i])add(v,p[i],a.actions[w.back()][i]);
            reduce13(v);
        }
        emit(pool,a.table.at(w));
    }
    assert(maps && pool);
}
