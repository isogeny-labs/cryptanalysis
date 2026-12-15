"""Insert counters into the exact parent source in a temporary directory."""
from pathlib import Path
import sys

src = Path('../s4_orbitbase_20261214/algebra.rs').read_text()
for token, index in [('self.add[x', 0), ('self.mul[x as usize][y', 1), ('*z = self.a(*z, row', 1),
                     ('self.neg[x', 2), ('let b = self.inv[', 3), ('let scale = self.f.inv[', 3)]:
    assert src.count(token) == 1
    src = src.replace(token, f'charge({index}); {token}')
Path(sys.argv[1]).write_text(src + """
thread_local! {static COUNTS: std::cell::Cell<[u64;4]>=std::cell::Cell::new([0;4]);}
fn charge(i:usize){COUNTS.with(|c|{let mut a=c.get();a[i]+=1;c.set(a)})}
fn take_counts()->[u64;4]{COUNTS.with(|c|c.replace([0;4]))}
""")
