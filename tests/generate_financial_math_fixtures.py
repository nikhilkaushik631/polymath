#!/usr/bin/env python3
"""Reproduce supplied-rate goldens with independent 70-digit Decimal arithmetic.

Default: compare, without rewriting. --write deliberately replaces the fixture.
No third-party modules, app execution, network access or Rust implementation calls.
Only descriptive formula/assumption strings are copied from the Rust source;
all expected numeric values are independently calculated below.
"""
import argparse
import json,re
from decimal import Decimal as D, localcontext, ROUND_HALF_EVEN
from pathlib import Path
root=Path(__file__).resolve().parents[1]
src=(root/'crates/local-tools/src/financial_math.rs').read_text()
assumptions=re.search(r'const ASSUMPTIONS: &str = "([^"]+)";',src)[1]
rounding=re.search(r'const ROUNDING: &str = "([^"]+)";',src)[1]
# Formula strings are explanatory metadata; expected numeric results below use
# independent 70-digit Decimal arithmetic, not the Rust implementation.
formulas=re.findall(r'"formula":"([^"]+)"',src)
limits=re.findall(r'"limitation":"([^"]+)"',src)
def fixed(n,places=2):
 n=D(n); q=n.quantize(D(1).scaleb(-places),rounding=ROUND_HALF_EVEN)
 return format(abs(q) if q==0 else q,f'.{places}f')
def calculate(id,p):
 get=lambda k:D(p[k])
 if id=='simple-interest':
  a,r,y=map(get,['principal','rate','years']);i=a*r*y/100
  o=dict(principal=fixed(a),annual_rate_percent=fixed(r,6),years=fixed(y,6),interest=fixed(i),final_balance=fixed(a+i),formula=formulas[0])
 elif id=='compound-interest':
  a,r=get('principal'),get('rate');y=int(p['years']);f={'Annual':1,'Semiannual':2,'Quarterly':4,'Monthly':12,'Daily (365)':365}[p['frequency']];b=a*(1+r/(100*f))**(y*f)
  o=dict(principal=fixed(a),nominal_annual_rate_percent=fixed(r,6),years=y,compounds_per_year=f,interest=fixed(b-a),final_balance=fixed(b),formula=formulas[1])
 elif id=='cagr-calculator':
  a,b,y=map(get,['start','end','years']);c=((b/a).ln()/y).exp()-1
  o=dict(starting_value=fixed(a),ending_value=fixed(b),years=fixed(y,6),cagr_percent=fixed(c*100,6),total_change_percent=fixed((b-a)/a*100,6),formula=formulas[2])
 elif id=='inflation-calculator':
  a,r=get('amount'),get('rate');y=int(p['years']);factor=(1+r/100)**y
  o=dict(amount_today=fixed(a),annual_inflation_percent=fixed(r,6),years=y,future_equivalent_cost=fixed(a*factor),future_purchasing_power_in_today_units=fixed(a/factor),formula=formulas[3])
 elif id=='rule-of-72':
  r=get('rate');approx=72/r;exact=D(2).ln()/(1+r/100).ln()
  o=dict(annual_rate_percent=fixed(r,6),approximate_doubling_years=fixed(approx,6),annual_compound_doubling_years=fixed(exact,6),approximation_error_years=fixed(approx-exact,6),formula=formulas[4],limitation=limits[0])
 else:
  r=get('rate');n=int(p['months']);step=1+r/1200;g=step**n
  # Sum the separate cash flows instead of Rust's expm1 ratio.
  start=p['timing']=='Start of month';f=sum(step**(i+int(start)) for i in range(n))
  if id=='sip-calculator':
   a=get('monthly');b=a*f;c=a*n
   o=dict(monthly_contribution=fixed(a),nominal_annual_rate_percent=fixed(r,6),months=n,timing=p['timing'],total_contributions=fixed(c),investment_growth=fixed(b-c),final_balance=fixed(b),formula=formulas[5])
  else:
   a,b=get('current'),get('target');future=a*g;needed=max(D(0),(b-future)/f);payment=fixed(needed);projected=future+D(payment)*f
   o=dict(current_savings=fixed(a),target_balance=fixed(b),nominal_annual_rate_percent=fixed(r,6),months=n,timing=p['timing'],future_current_savings=fixed(future),target_reached_without_contributions=future>=b,monthly_contribution_estimate=payment,projected_balance_with_rounded_contribution=fixed(projected),shortfall_with_rounded_contribution=fixed(max(D(0),b-projected)),formula=formulas[6],limitation=limits[1])
 o.update(assumptions=assumptions,rounding=rounding)
 return o
rows={
'simple-interest': [dict(principal='1000',rate='5',years='3'),dict(principal='0',rate='1000',years='100'),dict(principal='1000000000000',rate='0',years='100'),dict(principal='2500.25',rate='2.5',years='1.5')],
'compound-interest':[dict(principal='1000',rate='10',years='2',frequency='Annual'),dict(principal='1000',rate='12',years='1',frequency='Monthly'),dict(principal='1000',rate='-10',years='2',frequency='Annual'),dict(principal='1000000000000',rate='0',years='100',frequency='Daily (365)')],
'cagr-calculator':[dict(start='1000',end='1331',years='3'),dict(start='100',end='64',years='2'),dict(start='0.01',end='0.01',years='0.01'),dict(start='100',end='121',years='0.5')],
'inflation-calculator':[dict(amount='1000',rate='5',years='2'),dict(amount='1000',rate='-10',years='2'),dict(amount='0',rate='1',years='100'),dict(amount='1000000000000',rate='1000',years='0')],
'rule-of-72':[dict(rate=r) for r in ['6','8','100','0.000001']],
'savings-goal':[dict(current='0',target='1200',rate='0',months='12',timing='End of month'),dict(current='0',target='100',rate='0',months='3',timing='End of month'),dict(current='200',target='100',rate='0',months='12',timing='Start of month'),dict(current='100',target='1000',rate='12',months='12',timing='Start of month')],
'sip-calculator':[dict(monthly='100',rate='0',months='12',timing='End of month'),dict(monthly='100',rate='12',months='2',timing='End of month'),dict(monthly='100',rate='12',months='2',timing='Start of month'),dict(monthly='100',rate='-12',months='12',timing='End of month')]
}
rows['compound-interest'].extend([
 dict(principal='0',rate='1000',years='100',frequency='Monthly'),
 dict(principal='0',rate='1000',years='100',frequency='Daily (365)'),
])
rows['inflation-calculator'].append(dict(amount='0',rate='1000',years='100'))
rows['sip-calculator'].append(dict(monthly='0',rate='1000',months='1200',timing='End of month'))
rows['savings-goal'].extend([
 dict(current='0',target='0',rate='1000',months='1200',timing='End of month'),
 dict(current='100',target='100',rate='-12',months='12',timing='End of month'),
 dict(current='0',target='0.01',rate='0',months='1200',timing='End of month'),
])
rows['savings-goal'].extend([
 dict(current='0.75',target='0.90',rate='240',months='1',timing='End of month'),
 dict(current='0.75',target='0.90',rate='239.999999',months='1',timing='End of month'),
])
with localcontext() as c:
 c.prec=70
 cases=[dict(id=id,input='',parameters=p,expectedExtension='json',expectedJson=calculate(id,p),status='registered_source_candidate') for id,values in rows.items() for p in values]
assert len(cases)==37
document=dict(schemaVersion=1,status='registered_source_candidate',scope='Seven supplied-rate arithmetic scenarios; registered source candidate; Rust/host/native/package acceptance pending.',reference='Expected values calculated independently with Python Decimal at 70-digit precision; periodic cash flows summed individually.',generator='python3 tests/generate_financial_math_fixtures.py --write',cases=cases)
text=json.dumps(document,ensure_ascii=False,indent=2)+'\n'
path=root/'docs/testing/utilities-financial-math.json'
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--write',action='store_true',help='Replace the golden fixture with the independently generated result')
args=parser.parse_args()
if args.write:
 path.write_text(text)
 print(f'Wrote {len(cases)} independent Decimal goldens to {path}')
else:
 if not path.is_file() or path.read_text()!=text:
  raise SystemExit('Fixture differs from independent Decimal reference; inspect changes before using --write.')
 print(f'All {len(cases)} goldens exactly reproduce; no files changed.')
