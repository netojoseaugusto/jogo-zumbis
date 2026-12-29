"""Mediana, razão pareada para Rust e intervalo de 95% por reamostragem das dez rodadas."""
import gzip,json,statistics as s,random,os
L=['c','rust','blood','javascript'];N={'c.wasm':'c','rust.wasm':'rust','blood.wasm':'blood','javascript/api.js':'javascript'}
D={}
for f in ('1000','10000'):
  for l in gzip.open(os.path.join(os.path.dirname(os.path.abspath(__file__)),f+'.jsonl.gz'),'rt'):
    r=json.loads(l);D[r['z'],N[r['v']],r['bl']]=r
random.seed(1);tot=lambda r:[a+b for a,b in zip(r['a'],r['d'])]
F={'simulação':lambda r:s.median(r['a']),'desenho':lambda r:s.median(r['d']),'soma':lambda r:s.median(r['a'])+s.median(r['d']),'quadro':lambda r:s.median(tot(r)),'% >16,7':lambda r:100*sum(x>16.667 for x in tot(r))/len(r['a'])}
def ic(y):
  m=sorted(s.median(random.choices(y,k=len(y))) for _ in range(5000));return m[125],m[4874]
for z in (1000,10000):
  B=[b for b in range(10) if all((z,v,b) in D for v in L)];print('##',z,'blocos',B,{v:{D[z,v,b]['hash'] for b in B} for v in L})
  for k,f in F.items():
    for v in L:
      x=[f(D[z,v,b]) for b in B];o='%-10s %-11s med %.3f [%.3f, %.3f] min-max %.3f-%.3f'%(k,v,s.median(x),*ic(x),min(x),max(x))
      if k[0]!='%':
        y=[a/f(D[z,'rust',b]) for a,b in zip(x,B)];o+=' | r %.3f [%.3f, %.3f] <1: %d/%d'%(s.median(y),*ic(y),sum(t<1 for t in y),len(y))
      print(o)
  E={v:[min(D[z,v,b]['a'][i] for b in B) for i in range(3600)] for v in L};G={v:[min(D[z,v,b]['d'][i] for b in B) for i in range(3600)] for v in L}
  print('minimo por passo r sim',{v:round(s.median(E[v])/s.median(E['rust']),3) for v in L},'des',{v:round(s.median(G[v])/s.median(G['rust']),3) for v in L})
