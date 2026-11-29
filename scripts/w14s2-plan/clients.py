#!/usr/bin/env python3
"""Generate external Rust contract clients from the normative signature schema.

Positive clients construct/destructure every public item and type-check its
fields, variants, traits and function pointer. They never invoke the analyzer.
The same generator targets the plan stub or the future runtime API.
"""
import argparse
import importlib.util
from pathlib import Path
import re

HERE=Path(__file__).resolve().parent
SPEC=importlib.util.spec_from_file_location('plan_clients_inventory',HERE/'inventory.py')
I=importlib.util.module_from_spec(SPEC);SPEC.loader.exec_module(I)


def fields(text):
    out=[]
    for item in I.RUNS.split_top(text):
        item=item.strip().removeprefix('pub ')
        if not item:
            continue
        name,kind=item.split(':',1)
        out.append((name.strip(),kind.strip()))
    return out


def field_checks(items):
    return '\n'.join(f'let _: &{kind} = {name};' for name,kind in items)


def named_constructor(ty,prefix,items):
    return f'let _: {ty} = {prefix} {{ '+', '.join(f'{n}: {n}.clone()' for n,_ in items)+' };'


def positive(module,stub):
    out=['#![allow(dead_code)]',f'use mr_codec::{module} as api;','use api::plan::*;',
         'use api::typed::{Opens, Who};',
         'fn main() { let _: fn(&PlanRequest, api::Network) -> PlanAnalysis = api::analyze_create_plan; }']
    for name,text in I.declarations(stub):
        # The schema is nested in api::plan; clients live at their own crate root.
        text=text.replace('super::Network','api::Network')
        m=re.search(r'pub (struct|enum|const)\s+'+re.escape(name)+r'(<T>)?',text)
        I.require(m is not None,'unreadable declaration '+name)
        kind=m.group(1);generic=m.group(2) is not None
        if kind=='const':
            v=re.fullmatch(r'pub const (\w+):\s*(\w+)\s*=\s*([0-9_]+);',text[m.start():])
            I.require(v is not None,'unsupported contract constant')
            out += [f'const _: {v.group(2)} = {name};',f'const _: () = assert!({name} == {v.group(3)});']
            continue
        ty=name+('<T>' if generic else '')
        derives=re.search(r'#\[derive\(([^)]+)\)\]',text)
        I.require(derives is not None,'missing declared traits')
        traits=[x.strip() for x in derives.group(1).split(',')]
        bounds=' + '.join('std::fmt::Debug' if x=='Debug' else x for x in traits)
        header=f'fn check_{name.lower()}'+('<T: std::fmt::Debug + Clone + Eq>' if generic else '')+f'(v: &{ty}) {{'
        body=[header,f'let _: {ty} = v.clone();',f'fn declared_traits<U: {bounds}>() {{}}',f'declared_traits::<{ty}>();']
        if kind=='struct' and '(' in text[m.end():].split('{',1)[0]:
            # The only tuple struct in the contract is PlanId(u64).
            tail=text[m.end():].strip();match=re.fullmatch(r'\(pub ([^)]+)\);',tail)
            I.require(match is not None,'unsupported tuple struct')
            body += [f'let {name}(x) = v;',f'let _: &{match.group(1)} = x;',f'let _: {ty} = {name}(*x);']
        else:
            inner=text[text.index('{',m.end())+1:-1]
            if kind=='struct':
                items=fields(inner)
                body += [f'let {name} {{ '+', '.join(n for n,_ in items)+' } = v;',field_checks(items),named_constructor(ty,name,items)]
            else:
                body.append('match v {')
                for item in I.RUNS.split_top(inner):
                    item=item.strip()
                    if not item:
                        continue
                    label=re.match(r'\w+',item).group()
                    rest=item[len(label):].strip()
                    prefix=name+'::'+label
                    if rest.startswith('{'):
                        items=fields(rest[1:-1])
                        body += [prefix+' { '+', '.join(n for n,_ in items)+' } => {',field_checks(items),named_constructor(ty,prefix,items),'},']
                    elif rest.startswith('('):
                        types=[x.strip() for x in I.RUNS.split_top(rest[1:-1])]
                        names=[f'x{i}' for i in range(len(types))]
                        body += [prefix+'('+', '.join(names)+') => {',field_checks(list(zip(names,types))),f'let _: {ty} = {prefix}('+', '.join(n+'.clone()' for n in names)+');','},']
                    else:
                        I.require(not rest,'unknown enum syntax')
                        body.append(f'{prefix} => {{ let _: {ty} = {prefix}; }},')
                body.append('}')
        body.append('}');out.extend(body)
    return '\n'.join(out)+'\n'


def negative(module,kind):
    targets={'CreateRequest':'mr_codec::api::CreateRequest','Card':'mr_codec::card::Card',
             'Walk':'mr_codec::walk::Walk','Path':'mr_codec::paths::Path'}
    if kind=='network':
        signature=f'fn bad(req: &mr_codec::{module}::plan::PlanRequest)'
        args='req'
    else:
        signature=f'fn bad(req: &{targets[kind]})';args='req, mr_codec::Network::Signet'
    return '#![allow(dead_code)]\n'+signature+' {\n'+f'let _ = mr_codec::{module}::analyze_create_plan({args});\n'+'}\nfn main() {}\n'


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--mode',choices=['stub','runtime'],required=True)
    p.add_argument('--negative',choices=['CreateRequest','Card','Walk','Path','network'])
    a=p.parse_args();module='api_stub::api' if a.mode=='stub' else 'api'
    print(negative(module,a.negative) if a.negative else positive(module,(I.ROOT/I.STUB).read_text()),end='')


if __name__=='__main__':
    main()
