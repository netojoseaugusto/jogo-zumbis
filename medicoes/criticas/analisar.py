"""Uso: analisar.py medidas.jsonl variante_de_base. Mostra a mediana, a razão pareada por bloco\ne um intervalo por reamostragem. Com 3 blocos, o intervalo é só o mínimo e o máximo."""
import json,sys,statistics as s,random,collections
R=[json.loads(l) for l in open(sys.argv[1])];b=sys.argv[2]
D=collections.defaultdict(dict)
q=lambda x,p:sorted(x)[int(p*len(x)+.9999)-1]
F={'sim med':lambda r:s.median(r['a']),'des med':lambda r:s.median(r['d']),'tot med':lambda r:s.median([x+y for x,y in zip(r['a'],r['d'])]),'tot p99':lambda r:q([x+y for x,y in zip(r['a'],r['d'])],.99),'>16.7%':lambda r:100*sum(x+y>16.67 for x,y in zip(r['a'],r['d']))/len(r['a'])}
for r in R:D[r['v']][r['bl']]=r
random.seed(1)
for v in D:
  o=[v.ljust(20),'n=%d'%len(D[v])]
  for k,f in F.items():
    B=[i for i in D[v] if i in D[b]];x=[f(D[v][i]) for i in B]
    if k=='>16.7%':o.append(k+' '+'/'.join('%.1f'%t for t in x));continue
    y=[a/f(D[b][i]) for a,i in zip(x,B)]
    m=sorted(s.median(random.choices(y,k=len(y))) for _ in range(2000));o.append('%s %.3f r=%.3f [%.3f,%.3f]'%(k,s.median(x),s.median(y),m[50],m[1949]))
  print(' | '.join(o))
print({v:{r['hash'] for r in D[v].values()} for v in D})
