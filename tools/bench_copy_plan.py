"""Compare the CPU upload planners against e59e1d6. Run from the repo root.

This extracts the actual pure Rust routines, without D3D12 or a game, and
times both versions in the same executable. Requires the baseline in git.
"""
from pathlib import Path
from subprocess import check_output, run
from tempfile import TemporaryDirectory

GPU = Path('crates/larp-gpu/src')


def between(text, start, end):
    pos = text.index(start)
    return text[pos:text.index(end, pos)]


def planner(module, source):
    spans = between(source, '#[derive(Default)]\nstruct Spans', '/// The copies `copies`')
    core = between(source, '#[derive(Default)]\nstruct GenSpans', '#[cfg(test)]\nmod copy_runs_tests')
    return f'mod {module} {{use super::*;\n' + spans + core.replace(
        'fn copy_runs_core', 'pub fn copy_runs_core'
    ) + '}\n'


def main():
    stage = (GPU / 'descriptor/stage.rs').read_text(encoding='utf-8')
    source = 'use std::hash::Hasher;\n' + between(
        stage, '#[derive(Default)]\npub(crate) struct KeyHasher', '/// A kept view: a record'
    )
    source += """
type FastMap<K,V> = std::collections::HashMap<K,V,std::hash::BuildHasherDefault<KeyHasher>>;
const KEEP_BYTES:usize = 256 << 10;
"""
    old = check_output(['git', 'show', 'e59e1d6:crates/larp-gpu/src/host.rs']).decode()
    source += planner('baseline', old)
    source += planner('candidate', (GPU / 'host.rs').read_text(encoding='utf-8'))
    with TemporaryDirectory() as directory:
        path = Path(directory) / 'bench.rs'
        binary = path.with_suffix('.exe')
        path.write_text(source + BENCH, encoding='utf-8')
        run(['rustc', '--edition=2024', '-O', path, '-o', binary], check=True)
        run([binary], check=True)


BENCH = """
use std::{hint::black_box,time::Instant};
type Batch=Vec<(usize,u64,u64)>;
#[inline(never)]
fn plan(input:&Batch, fast:bool)->Vec<Vec<usize>>{
 if fast {candidate::copy_runs_core(input.len(),true,|i|input[i])}
 else {baseline::copy_runs_core(input.len(),|i|input[i])}
}
fn main(){
 for name in ["ordered","mixed-disjoint","overlap","repeated","small"] {
  let n=if name=="small" {8} else {2048};
  let repeats=if n==8{25000}else{100};
  let v:Batch=(0..n).map(|i|match name{
    "ordered"=>(1,i*64,64),
    "mixed-disjoint"|"small"=>((i%16) as usize,i*64,64),
    "overlap"=>((i%4) as usize,((i*853)%2048)*16,96),
    _=>(1,(i%32)*32,256)
  }).collect();
  assert_eq!(plan(&v,true),plan(&v,false));
  let mut times=[vec![],vec![]];
  for it in 0..13 {
    for j in 0..2{
      let b=(it+j)%2;
      let start=Instant::now();
      for _ in 0..repeats {black_box(plan(black_box(&v),b==1));}
      times[b].push(start.elapsed().as_nanos()/repeats);
    }
  }
  for t in &mut times {t.sort();}
  println!("{name}: {} -> {} ns",times[0][6],times[1][6]);
 }
}
"""

if __name__ == '__main__':
    main()
