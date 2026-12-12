#!/usr/bin/env python3
"""Independent authored time-tool proposals; no application imports or outputs."""
from pathlib import Path
from datetime import datetime, date, timedelta, timezone
from decimal import Decimal, ROUND_HALF_UP
from zoneinfo import ZoneInfo, TZPATH
import hashlib
import json
import re

ROOT = Path(__file__).resolve().parent
UTC = timezone.utc
EPOCH = datetime(1970, 1, 1, tzinfo=UTC)
NS = 1_000_000_000
WEEKDAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday']
ZONES = ['UTC', 'America/New_York', 'Europe/London', 'Asia/Kolkata', 'Asia/Tokyo',
         'Asia/Kathmandu', 'Australia/Lord_Howe', 'Pacific/Apia', 'Europe/Berlin']
cases, invalid, state_cases = [], [], []

def instant(text):
    match = re.fullmatch(r'(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.(\d{1,9}))?(Z|[+-]\d\d:\d\d)', text)
    if not match:
        raise ValueError('strict explicit instant required')
    base, fraction, offset = match.groups()
    if base[-2:] == '60':
        raise ValueError('leap second not normalized')
    dt = datetime.fromisoformat(base + ('+00:00' if offset == 'Z' else offset)).astimezone(UTC)
    delta = dt - EPOCH
    return (delta.days * 86400 + delta.seconds) * NS + int((fraction or '').ljust(9, '0') or 0)

def utc_text(value):
    seconds, nanos = divmod(value, NS)
    dt = EPOCH + timedelta(seconds=seconds)
    return dt.strftime('%Y-%m-%dT%H:%M:%S') + ('.' + f'{nanos:09d}'.rstrip('0') if nanos else '') + 'Z'

def seconds_text(value):
    sign = '-' if value < 0 else ''
    seconds, nanos = divmod(abs(value), NS)
    return sign + str(seconds) + ('.' + f'{nanos:09d}'.rstrip('0') if nanos else '')

def civil(text, zone, policy='Reject'):
    if not re.fullmatch(r'\d{4}-\d\d-\d\dT\d\d:\d\d(?::\d\d)?', text):
        raise ValueError('strict local date/time required')
    local = datetime.fromisoformat(text)
    tz = ZoneInfo(zone)
    guesses = sorted({local.replace(tzinfo=tz, fold=fold).astimezone(UTC) for fold in (0, 1)})
    valid = [value for value in guesses if value.astimezone(tz).replace(tzinfo=None) == local]
    kind = 'unique' if len(valid) == 1 else ('fold' if len(valid) == 2 else 'gap')
    if kind != 'unique' and policy == 'Reject':
        raise ValueError(kind)
    choices = valid or guesses
    result = choices[-1] if policy == 'Later' else choices[0]
    return instant(result.isoformat()), kind

def offset_text(seconds):
    sign = '+' if seconds >= 0 else '-'
    hours, remainder = divmod(abs(seconds), 3600)
    minutes, seconds = divmod(remainder, 60)
    return f'{sign}{hours:02d}:{minutes:02d}' + (f':{seconds:02d}' if seconds else '')

def row(value, zone):
    seconds, nanos = divmod(value, NS)
    local = (EPOCH + timedelta(seconds=seconds)).astimezone(ZoneInfo(zone))
    offset = int(local.utcoffset().total_seconds())
    clock = local.strftime('%H:%M:%S') + ('.' + f'{nanos:09d}'.rstrip('0') if nanos else '')
    status = 'working' if 9 <= local.hour < 18 else ('night' if local.hour < 7 or local.hour >= 22 else 'off-hours')
    return {'zone': zone, 'local': local.strftime('%Y-%m-%dT') + clock + offset_text(offset),
            'date': local.date().isoformat(), 'time': clock, 'weekday': WEEKDAYS[local.weekday()],
            'offsetSeconds': offset, 'offset': offset_text(offset), 'dayStatus': status}

def add(name, tool, request, expected, oracle):
    cases.append({'name': name, 'id': tool, 'request': request, 'expected': expected, 'oracle': oracle})

def reject(name, tool, request, error_class):
    invalid.append({'name': name, 'id': tool, 'request': request, 'expectedErrorClass': error_class})

def zones_case(name, tool, source=None, zone='UTC', targets=None, policy='Reject', reference=None, live=False):
    targets = targets if targets is not None else ['UTC', 'America/New_York', 'Europe/London', 'Asia/Kolkata', 'Asia/Tokyo']
    if live:
        value, resolution = instant(reference), 'explicit-reference'
        request = {'mode': 'Live', 'reference': reference, 'sourceZone': zone, 'zones': targets}
    else:
        value, resolution = civil(source, zone, policy)
        request = {'mode': 'Fixed', 'local': source, 'sourceZone': zone, 'zones': targets, 'disambiguation': policy}
    unique = list(dict.fromkeys(targets))
    unique = [target for target in unique if target != zone]
    add(name, tool, request, {'utc': utc_text(value), 'resolution': resolution, 'source': row(value, zone),
                            'rows': [row(value, target) for target in unique]}, 'Python stdlib datetime/zoneinfo; literal civil inputs')

zones_case('Epoch across midnight and half-hour zone', 'timezone-converter', '1970-01-01T00:00:00')
zones_case('Kathmandu quarter-hour offset', 'timezone-converter', '2024-01-01T00:00:00', targets=['Asia/Kathmandu'])
zones_case('Converter preserves minute and second precision', 'timezone-converter', '2024-06-01T12:34:56', zone='Asia/Kolkata', targets=['UTC','Asia/Tokyo'])
zones_case('Duplicate additions suppressed, source omitted, order preserved', 'timezone-converter', '2024-01-01T00:00:00', targets=['Asia/Tokyo','UTC','Asia/Tokyo','Europe/London','Europe/London'])
zones_case('World Clock fixed moment uses same comparison controls', 'world-clock', '2024-01-01T00:00:00', zone='Asia/Kolkata')
for ref in ['2024-01-01T00:00:00Z','2024-01-01T00:00:01Z','2024-11-03T05:59:59Z','2024-11-03T06:00:00Z']:
    zones_case('World Clock live explicit tick '+ref, 'world-clock', zone='America/New_York', reference=ref, live=True)
for local,zone,kind in [('2024-03-10T02:30','America/New_York','gap'),('2024-11-03T01:30','America/New_York','fold'),
 ('2024-03-31T01:30','Europe/London','gap'),('2024-10-27T01:30','Europe/London','fold'),
 ('2024-10-06T02:15','Australia/Lord_Howe','gap'),('2024-04-07T01:45','Australia/Lord_Howe','fold'),
 ('2011-12-30T12:00','Pacific/Apia','gap')]:
    for policy in ['Earlier','Later']:
        zones_case(f'{zone} {kind} {policy}', 'timezone-converter', local, zone, ['UTC'], policy)
    reject(f'{zone} {kind} Reject', 'timezone-converter', {'mode':'Fixed','local':local,'sourceZone':zone,'zones':['UTC'],'disambiguation':'Reject'}, 'NonexistentLocalTime' if kind=='gap' else 'AmbiguousLocalTime')
for clock,status in [('06:59:59','night'),('07:00:00','off-hours'),('08:59:59','off-hours'),('09:00:00','working'),
                     ('17:59:59','working'),('18:00:00','off-hours'),('21:59:59','off-hours'),('22:00:00','night')]:
    zones_case('Hours-of-day status '+clock, 'timezone-converter', '2024-01-01T'+clock, targets=['Europe/London'])
    assert cases[-1]['expected']['source']['dayStatus']==status

UNITS=[('year',365*86400),('month',30*86400),('week',7*86400),('day',86400),('hour',3600),('minute',60),('second',1)]
def relative_expected(delta):
    absolute = abs(delta)
    unit, scale = next(((unit,seconds) for unit,seconds in UNITS if absolute >= seconds*NS), ('second',1))
    rounded = (2*absolute + scale*NS) // (2*scale*NS)
    amount = int(rounded) * (-1 if delta < 0 else 1)
    specials = {'day':{-1:'yesterday',0:'today',1:'tomorrow'},'week':{-1:'last week',0:'this week',1:'next week'},
                'month':{-1:'last month',0:'this month',1:'next month'},'year':{-1:'last year',0:'this year',1:'next year'}}
    if amount==0 and unit=='second': phrase='now'
    elif unit in specials and amount in specials[unit]: phrase=specials[unit][amount]
    else:
        words=f'{abs(amount):,} {unit}'+('s' if abs(amount)!=1 else '')
        phrase=('in '+words) if amount>0 else (words+' ago')
    whole,nanos=divmod(absolute,NS); days,remainder=divmod(whole,86400);hours,remainder=divmod(remainder,3600);minutes,seconds=divmod(remainder,60)
    hours_display=(Decimal(absolute)/Decimal(NS*3600)).quantize(Decimal('0.1'),rounding=ROUND_HALF_UP)
    return {'signedNanoseconds':str(delta),'signedSeconds':seconds_text(delta),'direction':'future' if delta>0 else ('past' if delta<0 else 'present'),
            'components':{'days':days,'hours':hours,'minutes':minutes,'seconds':seconds,'nanoseconds':nanos},
            'relative':{'unit':unit,'roundedValue':amount,'phrase':phrase},'absoluteTotalHours':str(hours_display)}

def relative_case(name, reference, target):
    delta=instant(target)-instant(reference)
    add(name,'relative-time',{'reference':reference,'target':target,'zone':'UTC'},relative_expected(delta),
        'Exact integer duration arithmetic; original English numeric:auto vocabulary; symmetric half-away rounding')

reference='2024-01-01T00:00:00Z'; base=instant(reference)
for magnitude in [0,1,59,60,89,90,3599,3600,5399,5400,86399,86400,6*86400,7*86400,29*86400,30*86400,364*86400,365*86400]:
    for sign in ([1] if magnitude==0 else [1,-1]):
        delta=sign*magnitude*NS
        relative_case(f'Relative threshold {sign*magnitude} seconds',reference,utc_text(base+delta))
for unit,seconds in [('day',86400),('week',7*86400),('month',30*86400),('year',365*86400)]:
    for sign in [1,-1]:
        relative_case(f'Relative {unit} symmetric half tie {sign}',reference,utc_text(base+sign*seconds*NS*3//2))
for fraction in [1,499999999,500000000,999999999,1500000000]:
    for sign in [1,-1]: relative_case(f'Relative fractional {sign*fraction} ns',reference,utc_text(base+sign*fraction))
for name,a,b in [('Exact duration future','2024-01-01T00:00:00Z','2024-01-02T02:03:04Z'),
 ('Exact duration past','2024-01-02T02:03:04Z','2024-01-01T00:00:00Z'),
 ('Leap February is29days, approximate four weeks','2024-02-01T00:00:00Z','2024-03-01T00:00:00Z'),
 ('Common February is28days, approximate four weeks','2023-02-01T00:00:00Z','2023-03-01T00:00:00Z'),
 ('Month-end Jan31toFeb29 is not calendar-month arithmetic','2024-01-31T00:00:00Z','2024-02-29T00:00:00Z'),
 ('Leap calendar year is366elapsed days','2024-01-01T00:00:00Z','2025-01-01T00:00:00Z')]: relative_case(name,a,b)

# Bounded arithmetic weekdays: no day-by-day implementation or production output.
def weekdays(start,end):
    days=(end-start).days; weeks,remainder=divmod(days,7)
    return weeks*5+sum((start.weekday()+offset)%7<5 for offset in range(remainder))
def countdown_case(name,reference,target,zone='UTC',label='Launch'):
    a,b=instant(reference),instant(target); delta=b-a
    a_date=row(a,zone)['date'];b_date=row(b,zone)['date']
    data=relative_expected(delta)
    expected={'label':label,'targetUtc':utc_text(b),'targetLocal':row(b,zone)['local'],
              'state':'remaining' if delta>0 else ('elapsed' if delta<0 else 'reached'),
              'signedSeconds':data['signedSeconds'],'components':data['components'],
              'weekdaysRemaining':None if delta<0 else weekdays(date.fromisoformat(a_date),date.fromisoformat(b_date)),
              'weekdayPolicy':'target-zone dates [reference date, target date), Monday-Friday; no holidays'}
    add(name,'countdown-timer',{'reference':reference,'target':target,'zone':zone,'label':label},expected,
        'Python datetime/zoneinfo local dates plus integer duration and whole-week/remainder weekday arithmetic')
for name,ref,target,zone in [
 ('Countdown zero','2024-01-01T00:00:00Z','2024-01-01T00:00:00Z','UTC'),
 ('Countdown one second future','2024-01-01T00:00:00Z','2024-01-01T00:00:01Z','UTC'),
 ('Countdown one second elapsed','2024-01-01T00:00:01Z','2024-01-01T00:00:00Z','UTC'),
 ('Countdown same weekday zero calendar-date count','2024-01-05T09:00:00Z','2024-01-05T17:00:00Z','UTC'),
 ('Countdown FridaytoMonday counts Friday only','2024-01-05T09:00:00Z','2024-01-08T09:00:00Z','UTC'),
 ('Countdown SaturdaytoMonday countszero','2024-01-06T09:00:00Z','2024-01-08T09:00:00Z','UTC'),
 ('Countdown MondaytoMonday countsfive','2024-01-01T09:00:00Z','2024-01-08T09:00:00Z','UTC'),
 ('Countdown leapday','2024-02-28T00:00:00Z','2024-03-01T00:00:00Z','UTC'),
 ('Countdown common February','2023-02-28T00:00:00Z','2023-03-01T00:00:00Z','UTC'),
 ('Countdown NewYork spring local day23hours','2024-03-10T05:00:00Z','2024-03-11T04:00:00Z','America/New_York'),
 ('Countdown NewYork fall local day25hours','2024-11-03T04:00:00Z','2024-11-04T05:00:00Z','America/New_York'),
 ('Countdown localdate differsfromUTC','2024-01-04T20:00:00Z','2024-01-07T20:00:00Z','Asia/Kolkata'),
 ('Countdown yearly NewYear','2024-12-31T23:59:59Z','2025-01-01T00:00:00Z','UTC'),
 ('Countdown exact fraction','2024-01-01T00:00:00.999999999Z','2024-01-01T00:00:01Z','UTC')]:
    countdown_case(name,ref,target,zone)
countdown_case('Countdown long interval uses bounded calendar arithmetic','2000-01-01T00:00:00Z','2100-01-01T00:00:00Z')
countdown_case('Countdown label is inert Unicode text','2024-01-01T00:00:00Z','2024-01-02T00:00:00Z',label='<Launch> 界 & family')

# Original literal event/state checkpoints, not outputs from a timing implementation.
def step(action,at,**expected): return {'action':action,'atMs':str(at),'expected':expected}
def scenario(name,mode,steps,config=None):
    state_cases.append({'name':name,'id':'stopwatch','mode':mode,'config':config or {},'steps':steps,
                        'oracle':'Literal authored monotonic-millisecond trace; no real waiting, wall clock or audio'})
laps=[{'number':1,'splitMs':'1250','cumulativeMs':'1250'},{'number':2,'splitMs':'2250','cumulativeMs':'3500'}]
scenario('Stopwatch pause doesnot accrue, resume and chronologicalcopy','Stopwatch',[
 step('Start',0,running=True,elapsedMs='0'),step('Lap',1250,running=True,elapsedMs='1250',lapsChronological=laps[:1]),
 step('Pause',2500,running=False,elapsedMs='2500'),step('Tick',9000,running=False,elapsedMs='2500'),
 step('Resume',10000,running=True,elapsedMs='2500'),step('Lap',11000,running=True,elapsedMs='3500',lapsChronological=laps,
 displayLapOrder=[2,1],shortestLapNumbers=[1],longestLapNumbers=[2],copyText='1\t00:00:01.250\t00:00:01.250\n2\t00:00:02.250\t00:00:03.500'),
 step('Reset',12000,running=False,elapsedMs='0',lapsChronological=[],copyText='')])
scenario('Equal laps have no artificial best/worst distinction','Stopwatch',[
 step('Start',100),step('Lap',1100),step('Lap',2100,elapsedMs='2000',shortestLapNumbers=[],longestLapNumbers=[],
 copyText='1\t00:00:01.000\t00:00:01.000\n2\t00:00:01.000\t00:00:02.000')])
scenario('Singlelap hasno fastest/slowest designation','Stopwatch',[step('Start',0),step('Lap',1,shortestLapNumbers=[],longestLapNumbers=[],copyText='1\t00:00:00.001\t00:00:00.001')])
scenario('Stopwatch hours do not wrap at24','Stopwatch',[step('Start',0),step('Pause',90061001,elapsedMs='90061001',display='25:01:01.001')])
scenario('Timer pause/resume and single completion despite repeatedticks','Timer',[
 step('Start',0,running=True,remainingMs='5000',completed=False,newCompletionCount=0),
 step('Pause',2000,running=False,remainingMs='3000',progress={'elapsedMs':'2000','durationMs':'5000'}),step('Tick',9000,remainingMs='3000',newCompletionCount=0),
 step('Resume',10000,running=True,remainingMs='3000'),step('Tick',12999,remainingMs='1',completed=False),
 step('Tick',13000,running=False,remainingMs='0',completed=True,newCompletionCount=1,completionCueRequested=True),
 step('Tick',20000,remainingMs='0',newCompletionCount=0,completionCueRequested=False),
 step('Reset',21000,running=False,remainingMs='5000',completed=False)],{'minutes':0,'seconds':5,'sound':True})
scenario('Zero timer completes exactlyonce atStart','Timer',[
 step('Start',0,running=False,remainingMs='0',completed=True,newCompletionCount=1,completionCueRequested=False,progress={'numerator':1,'denominator':1}),
 step('Tick',1,newCompletionCount=0),step('Tick',99999,newCompletionCount=0)],{'minutes':0,'seconds':0,'sound':False})
scenario('Delayed timer tickclampszero withoutnegativecells','Timer',[
 step('Start',100),step('Tick',1000000,remainingMs='0',completed=True,newCompletionCount=1,completionCueRequested=False),
 step('Tick',1000001,newCompletionCount=0)],{'minutes':0,'seconds':1,'sound':False})
for minutes in [1,3,5,10,15,30,60]:
 scenario(f'Timer {minutes}minute preset','Timer',[step('Start',0,remainingMs=str(minutes*60000)),
 step('Tick',minutes*60000-1,remainingMs='1',completed=False),step('Tick',minutes*60000,remainingMs='0',completed=True,newCompletionCount=1)],
 {'presetMinutes':minutes,'sound':False})
scenario('Timer maximum independent minuteandsecond fields','Timer',[
 step('Start',0,remainingMs='86459000'),step('Tick',86459000,remainingMs='0',completed=True,newCompletionCount=1)],{'minutes':1440,'seconds':59,'sound':False})
scenario('Pomodoro fourth focusgets longbreak thenroundfive','Pomodoro',[
 step('Start',0,phase='Focus',round=1,remainingMs='60000'),step('Tick',60000,phase='Short break',round=1,remainingMs='60000',newCompletionCount=1),
 step('Tick',120000,phase='Focus',round=2,remainingMs='60000',newCompletionCount=1),
 step('Tick',180000,phase='Short break',round=2),step('Tick',240000,phase='Focus',round=3),
 step('Tick',300000,phase='Short break',round=3),step('Tick',360000,phase='Focus',round=4),
 step('Tick',420000,phase='Long break',round=4,remainingMs='120000'),step('Tick',540000,phase='Focus',round=5,remainingMs='60000'),
 step('Reset',540001,running=False,phase='Focus',round=1,remainingMs='60000')],{'focusMinutes':1,'shortMinutes':1,'longMinutes':2,'sound':False})
scenario('Delayed Pomodoro preservesphaseoverrun, oneaudiblecue','Pomodoro',[
 step('Start',0),step('Tick',545000,phase='Focus',round=5,remainingMs='55000',newCompletionCount=8,completionCueRequested=True),
 step('Tick',545000,phase='Focus',round=5,remainingMs='55000',newCompletionCount=0,completionCueRequested=False)],
 {'focusMinutes':1,'shortMinutes':1,'longMinutes':2,'sound':True})
scenario('Pomodoro pause freezes remainingphase','Pomodoro',[
 step('Start',0),step('Pause',30000,running=False,phase='Focus',round=1,remainingMs='30000'),
 step('Tick',90000,remainingMs='30000',newCompletionCount=0),step('Resume',100000),
 step('Tick',130000,running=True,phase='Short break',round=1,remainingMs='60000',newCompletionCount=1,completionCueRequested=False)],
 {'focusMinutes':1,'shortMinutes':1,'longMinutes':2,'sound':False})
scenario('Pomodoro default durations','Pomodoro',[step('Start',0,phase='Focus',round=1,remainingMs='1500000'),
 step('Tick',1500000,phase='Short break',round=1,remainingMs='300000')],{'focusMinutes':25,'shortMinutes':5,'longMinutes':15,'sound':False})
scenario('Pomodoro maximum settings','Pomodoro',[step('Start',0,remainingMs='10800000'),
 step('Tick',10800000,phase='Short break',remainingMs='3600000')],{'focusMinutes':180,'shortMinutes':60,'longMinutes':120,'sound':False})
scenario('Mode switch clearsactive elapsed andlaps afterconfirmedaction','Stopwatch',[
 step('Start',0),step('Lap',1000),{'action':'Switch mode','mode':'Timer','confirmed':True,'atMs':'2000','expected':{'mode':'Timer','running':False,'lapsChronological':[],'remainingMs':'300000'}}])
scenario('Cancelledmode switch preservesrunning stopwatch','Stopwatch',[
 step('Start',0),step('Lap',1000),{'action':'Switch mode','mode':'Timer','confirmed':False,'atMs':'2000','expected':{'mode':'Stopwatch','running':True,'elapsedMs':'2000','lapsChronological':[{'number':1,'splitMs':'1000','cumulativeMs':'1000'}]}}])

for tool in ['timezone-converter','world-clock']:
 for name,changes,cls in [
  ('invalid calendar date',{'local':'2024-02-30T12:00'},'InvalidLocalTime'),
  ('local offset silently ignored',{'local':'2024-01-01T12:00+05:30'},'InvalidLocalTime'),
  ('local zone annotation',{'local':'2024-01-01T12:00[UTC]'},'InvalidLocalTime'),
  ('leap second',{'local':'2024-01-01T12:00:60'},'InvalidLocalTime'),
  ('invalid source zone',{'sourceZone':'Not/A_Zone'},'InvalidTimeZone'),
  ('invalid destination zone',{'zones':['UTC','Not/A_Zone']},'InvalidTimeZone'),
  ('unsupported disambiguation',{'disambiguation':'Compatible'},'InvalidOption')]:
  request={'mode':'Fixed','local':'2024-01-01T12:00','sourceZone':'UTC','zones':['Asia/Tokyo'],'disambiguation':'Reject'};request.update(changes)
  reject(tool+' '+name,tool,request,cls)
for tool in ['relative-time','countdown-timer']:
 for value in ['2024-02-30T00:00:00Z','2024-01-01T00:00:60Z','2024-01-01T00:00:00','NaN','Infinity','2024-01-01T00:00:00.1234567890Z']:
  reject(tool+' invalidtarget '+value,tool,{'reference':reference,'target':value,'zone':'UTC'},'InvalidInstant')
 reject(tool+' missingexplicitreference',tool,{'target':'2024-01-02T00:00:00Z','zone':'UTC'},'MissingReference')
 reject(tool+' invalidzone',tool,{'reference':reference,'target':'2024-01-02T00:00:00Z','zone':'Not/A_Zone'},'InvalidTimeZone')
for field,value in [('minutes',-1),('minutes',1441),('minutes',1.5),('seconds',-1),('seconds',60),('seconds','NaN')]:
 reject('Timer invalid '+field+' '+str(value),'stopwatch',{'mode':'Timer','config':{'minutes':5,'seconds':0,field:value}},'InvalidDuration')
for field,value in [('focusMinutes',0),('focusMinutes',181),('shortMinutes',0),('shortMinutes',61),('longMinutes',0),('longMinutes',121)]:
 reject('Pomodoro invalid '+field+' '+str(value),'stopwatch',{'mode':'Pomodoro','config':{'focusMinutes':25,'shortMinutes':5,'longMinutes':15,field:value}},'InvalidDuration')
for value in ['-1','1.5','18446744073709551616','NaN']:
 reject('Invalidmonotonicstamp '+value,'stopwatch',{'mode':'Stopwatch','steps':[{'action':'Start','atMs':value}]},'InvalidMonotonicTime')
reject('Monotonic clock goesbackwards','stopwatch',{'mode':'Stopwatch','steps':[{'action':'Start','atMs':'100'},{'action':'Tick','atMs':'99'}]},'BackwardsMonotonicTime')
reject('Pausedstopwatch cannotlap','stopwatch',{'mode':'Stopwatch','steps':[{'action':'Start','atMs':'0'},{'action':'Pause','atMs':'10'},{'action':'Lap','atMs':'11'}]},'InvalidAction')
reject('Unknownstopwatchmode','stopwatch',{'mode':'Calendar alarm'},'InvalidOption')
reject('Nozonebudgetbypasswithduplicates','timezone-converter',{'mode':'Fixed','local':'2024-01-01T00:00','sourceZone':'UTC','zones':['Asia/Tokyo']*65,'disambiguation':'Reject'},'ZoneInputBudget')

# Initialization is pure with an explicit host-supplied reference and resolved zone.
# These are authored defaults, not evidence that OS local-zone discovery works.
initial_cases=[
 {'id':'timezone-converter','reference':'2024-06-01T07:04:56Z','localZone':'Asia/Kolkata','expected':{'mode':'Fixed','local':'2024-06-01T12:00:00','sourceZone':'Asia/Kolkata','zones':['UTC','America/New_York','Europe/London','Asia/Tokyo'],'suggestedAddZone':'Australia/Sydney'}},
 {'id':'world-clock','reference':'2024-06-01T07:04:56Z','localZone':'Asia/Kolkata','expected':{'mode':'Live','utc':'2024-06-01T07:04:56Z','sourceZone':'Asia/Kolkata','zones':['UTC','America/New_York','Europe/London','Asia/Tokyo']}},
 {'id':'relative-time','reference':'2024-03-11T12:00:00Z','localZone':'America/New_York','expected':{'targetUtc':'2024-03-08T12:00:00Z','targetLocal':'2024-03-08T07:00:00-05:00','policy':'Three elapsed24-hour days before reference, not subtracting three civil dates.'}},
 {'id':'countdown-timer','reference':'2024-12-31T20:00:00Z','localZone':'Asia/Kolkata','expected':{'targetLocal':'2026-01-01T00:00:00+05:30','targetUtc':'2025-12-31T18:30:00Z','policy':'NextJanuary1 after reference in the chosen local zone; local date is already2025Jan1.'}},
 {'id':'stopwatch','mode':'Stopwatch','expected':{'running':False,'elapsedMs':'0','lapsChronological':[]}},
 {'id':'stopwatch','mode':'Timer','expected':{'running':False,'minutes':5,'seconds':0,'remainingMs':'300000','sound':True}},
 {'id':'stopwatch','mode':'Pomodoro','expected':{'running':False,'phase':'Focus','round':1,'focusMinutes':25,'shortMinutes':5,'longMinutes':15,'sound':True}},
]

source=Path(__file__).read_bytes()
result={'schemaVersion':1,'status':'independent-next-batch-proposal-not-registered','date':'2026-12-12',
 'ids':['timezone-converter','world-clock','relative-time','countdown-timer','stopwatch'],
 'provenance':{'generatorSha256':hashlib.sha256(source).hexdigest(),'method':'Original literal inputs and event checkpoints; Python stdlib datetime/zoneinfo and exact integer/Decimal arithmetic. No production outputs. Bundle research is not hydrated browser acceptance.'},
 'cases':cases,'stateCases':state_cases,'initialCases':initial_cases,'invalidCases':invalid,
 'resourcePlans':[{'name':'Comparison row cap','policy':'At most32 distinct non-source rows, at most64 raw selections before deduplication; reject excess.'},
 {'name':'Lap cap','policy':'At most10,000 laps; the10,001st explicit Lap rejects without destroying the first10,000 or stopping elapsed time.'},
 {'name':'Long weekday interval','policy':'Use whole weeks plus<=6 remaining dates, not an unbounded daily loop.'},
 {'name':'Delayed Pomodoro','policy':'Compute completed full cycles arithmetically; return transition count and at mostone audible cue request per action, never allocate one item per elapsed phase.'}],
 'nativePlans':[{'name':'Five distinct routes','requirement':'Route defaults, allreferencecontrols, keyboard/scroll and light/dark/narrow125% validation; no automatic acceptance for separate timer/pomodoro-timer IDs.'},
 {'name':'Space focus','requirement':'Toggle only active timing workspace; typed spaces in editable text or combobox/search must not start/pause timers.'},
 {'name':'Local fallback','requirement':'Show resolved OS zone and any explicit UTC fallback, never silently assume local.'},
 {'name':'Sound and wake','requirement':'User-started local sound toggle with visible completion; platform adapter must prove suspend/background semantics. No alarms whileappclosed claim.'},
 {'name':'Announcements','requirement':'Do not announce every repaint/tick to screenreaders; explicit actions and completed phases get restrained status.'}]}
(ROOT/'fixturesproposal.json').write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
# Pin the actual independent timezone files, rather than implying the Rust TZDB was queried.
zone_files=[]
for zone in ZONES:
 for parent in TZPATH:
  p=Path(parent)/zone
  if p.is_file():
   b=p.read_bytes();zone_files.append({'zone':zone,'path':str(p),'bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()});break
provenance={'schemaVersion':1,'status':'proposal-only','contractSha256':hashlib.sha256((ROOT/'contract.md').read_bytes()).hexdigest(),'generatorSha256':hashlib.sha256(source).hexdigest(),
 'fixturesSha256':hashlib.sha256((ROOT/'fixturesproposal.json').read_bytes()).hexdigest(),
 'counts':{'pure':len(cases),'stateTraces':len(state_cases),'initialization':len(initial_cases),'rejections':len(invalid)},'pythonZoneFiles':zone_files,
 'research':'../next-time-tools-research.md','policyApproval':'Root accepted original native policies on12December2026; no user approval is needed for these implementation choices.',
 'limitations':['Reference controls inferred from hashed public bundles, not hydrated interaction.','English phrase literals are original Intl-style numeric:auto expectations with deliberately symmetric negative-half rounding; no browser oracle was run.','State traces use synthetic clocks and logical cue requests, not audio or sleep verification.','No Rust implementation, builds, native UI or registrations performed.']}
(ROOT/'provenance.json').write_text(json.dumps(provenance,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(provenance['counts']),provenance['fixturesSha256'])
