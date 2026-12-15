// Check the batched traversal against direct point addition with both global signs.
#define main main_census
#include "census.cpp"
#undef main
#include <map>
#include <sstream>
#include <utility>
struct Brute{
  using Row=std::vector<unsigned>;
  std::map<std::pair<F,F>,std::vector<Row>> fibers;
  void direct(const Census& c,Point a, unsigned start, Row row){
    if(row.size()==c.m){fibers[{a.x,a.y}].push_back(row);return;}
    for(unsigned j=start;j<c.B;j++){
      row.push_back(j);
      direct(c,add(a,c.pts[j]),j+1,row);
      direct(c,add(a,neg(c.pts[j])),j+1,row);
      row.pop_back();
    }
  }
  void compare(Census& c){
    direct(c,{},0,{});
    c.run();
    std::array<F,limit> freq{};
    F tot=0,identity=0;
    for(const auto& entry:fibers){
      const auto& fiber=entry.second;
      tot+=fiber.size();
      F x=entry.first.first;
      if(x==p)identity+=fiber.size();
      else assert(c.count[x]==std::min<size_t>(fiber.size(),2));
      if(fiber.size()==1)for(unsigned i:fiber.front())freq[i]++;
    }
    assert(tot==2*c.seen && identity==2*c.zeros);
    for(unsigned i=0;i<c.B;i++)assert(freq[i]==2*c.uniq[i]);
    std::cout<<"direct enumeration agrees\n";
  }
};
int main(){
  for(unsigned m:{4,6}){
    Census c(12,m);
    // Force repeated sums, a prefix at infinity and a final identity.
    c.pts[2]=add(c.pts[0],c.pts[1]);
    c.pts[5]=add(c.pts[3],c.pts[4]);
    c.pts[6]=add(c.pts[2],c.pts[3]);
    Brute{}.compare(c);
    assert(c.zeros>0 && c.unique<c.seen);
  }
}
