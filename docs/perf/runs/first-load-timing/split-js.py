import sys,re
s=open(sys.argv[1]).read()
n=len(s)
i=0;depth=0;start=0;stmts=[]
def skip_str(i,q):
    i+=1
    while i<n:
        c=s[i]
        if c=='\\': i+=2; continue
        if q=='`' and c=='$' and s[i+1:i+2]=='{':
            # template expression: scan to matching }
            d=1;i+=2
            while i<n and d:
                c2=s[i]
                if c2 in '\'"`': i=skip_str(i,c2); continue
                if c2=='{': d+=1
                elif c2=='}': d-=1
                i+=1
            continue
        if c==q: return i+1
        i+=1
    return i
prev=''
while i<n:
    c=s[i]
    if c in '\'"`': i=skip_str(i,c); prev='s'; continue
    if c=='/' and s[i+1:i+2]=='/' : 
        i=s.index('\n',i); continue
    if c=='/' and prev in '(,=:[!&|?{};' or (c=='/' and prev==''):
        # regex literal
        i+=1
        incls=False
        while i<n:
            c2=s[i]
            if c2=='\\': i+=2; continue
            if c2=='[': incls=True
            elif c2==']': incls=False
            elif c2=='/' and not incls: break
            i+=1
        i+=1
        while i<n and s[i].isalpha(): i+=1
        prev='r'; continue
    if c in '({[': depth+=1
    elif c in ')}]':
        depth-=1
        if depth==0 and c=='}':
            # a function/class declaration ends here unless followed by operators; treat as boundary if next is not , . ( ) 
            nxt=s[i+1:i+2]
            if nxt not in ',.()[=?:+-*&|' :
                stmts.append((start,i+1)); start=i+1
    elif c==';' and depth==0:
        stmts.append((start,i+1)); start=i+1
    if not c.isspace(): prev=c
    i+=1
stmts.append((start,n))
tot=0
rows=[]
for a,b in stmts:
    t=s[a:b].strip()
    if not t: continue
    rows.append((b-a,t))
rows.sort(reverse=True)
print('statements',len(rows),'total',sum(r[0] for r in rows))
for L,t in rows[:int(sys.argv[2]) if len(sys.argv)>2 else 20]:
    print(L, t[:110].replace('\n',' '))
# groups
def group(t):
    if re.match(r'^(async )?function [\w$]+\(',t) and '__wbindgen' in t or t.startswith('function') and re.search(r'\bi\.__wb',t): return 'wasm-bindgen glue'
    if 'wasm_split' in t or '__wasm_split' in t: return 'wasm-split loader'
    return 'other'
import collections
g=collections.Counter()
for L,t in rows: g[group(t)]+=L
print(g)
