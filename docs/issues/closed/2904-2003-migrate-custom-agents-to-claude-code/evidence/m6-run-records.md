# Scenario M6: the models of the rounds of pull requests #3002 and #3049

<!-- cspell:ignore worktrees isinstance -->

The records that the model column of section V6 of `../manual-verification-evidence.md` relies on for
pull requests #3002 and #3049 (the models of #2963 are in [`m3-run-records.md`](m3-run-records.md)).
Added in the review of pull request #3112 (finding F4). Printed at 2026-12-01 16:52 UTC, on the contributor's
machine, by the script below, which reads the Claude Code transcripts under
`~/.claude/projects/<project>/` and counts the `model` field of the assistant records of an agent
transcript, or of the owning session's transcript inside a time window. The transcripts stay local
(they also hold the contributor's own instructions and settings). The owning session is
`f958bd91-cb6c-4da3-8434-2ab81efb15bf`, which holds the replies of the review rounds that it ran
itself (it mentions the review `6026236623` of #3002 28 times and no other session does).
The windows are the times of the rounds' commits and pushes in the Processing Logs of the audit
records.

The script (run from the checkout; the folder name is that of the T4 to T11 checkout's project):

```python
import json,glob,collections,sys
root='/home/josecelano/.claude/projects/-home-josecelano-Documents-git-committer-me-github-torrust-torrust-tracker-agent-claude-02--claude-worktrees-youthful-mclaren-da13d4/'
def models(path,a='',b='z'):
    c=collections.Counter()
    for line in open(path):
        try:r=json.loads(line)
        except:continue
        m=r.get('message');ts=r.get('timestamp') or ''
        if isinstance(m,dict) and m.get('role')=='assistant' and m.get('model') and a<=ts<b: c[m['model']]+=1
    return dict(c)
print('## Agent runs (the `model` lines of each agent transcript)')
for m in sorted(glob.glob(root+'*/subagents/*.meta.json')):
    d=json.load(open(m))
    if not any(x in d.get('description','') for x in ('PR 3002','PR 3049')): continue
    j=m.replace('.meta.json','.jsonl')
    ts=[json.loads(x).get('timestamp') for x in open(j) if x.strip()]
    ts=[t for t in ts if t]
    print(f"- session `{m.split('/')[-3]}`, `{m.split('/')[-1][:-10]}`, {d['agentType']}, \"{d['description']}\", {ts[0][:16]}Z to {ts[-1][:16]}Z: {models(j)}")
print('\n## Owning-session windows (the assistant `model` lines of the session transcript in the window)')
W=[('#3002 round 2','2026-11-23T14:21','2026-11-23T14:40'),('#3002 round 5','2026-11-23T17:30','2026-11-23T17:45'),('#3002 round 6','2026-11-23T17:45','2026-11-23T17:55'),('#3002 round 7','2026-11-23T18:08','2026-11-23T18:30'),('#3049 round 4','2026-11-25T16:00','2026-11-25T16:25'),('#3049 round 5','2026-11-25T16:35','2026-11-25T16:55'),('#3049 round 6','2026-11-25T17:05','2026-11-25T17:20'),('#3049 round 7','2026-11-25T17:25','2026-11-25T17:40')]
for n,a,b in W: print(f"- {n}, {a}Z to {b}Z: {models(root+'f958bd91-cb6c-4da3-8434-2ab81efb15bf.jsonl',a,b)}")
```

Output:

```text
## Agent runs (the `model` lines of each agent transcript)
- session `1a45157f-320a-4a1d-a431-5b4431def927`, `agent-a8ae1e304650d8857`, pr-review-handler, "Process PR 3002 review round 4", 2026-11-23T16:52Z to 2026-11-23T17:23Z: {'claude-opus-5-5': 111}
- session `44a47ea8-4565-4e23-9c4d-bb61a08337db`, `agent-aad68447c7b26a282`, pr-review-handler, "Process PR 3002 review round 3", 2026-11-23T15:54Z to 2026-11-23T16:33Z: {'claude-opus-5-5': 146}
- session `70559074-f9a1-443f-b51b-b94ce5671a6b`, `agent-ab07ba104bfeda083`, pr-review-handler, "Process PR 3002 review round", 2026-11-23T13:57Z to 2026-11-23T14:21Z: {'claude-opus-5-5': 89}
- session `f958bd91-cb6c-4da3-8434-2ab81efb15bf`, `agent-a578f06207e6609cd`, general-purpose, "Process review round 3 on PR 3049", 2026-11-25T14:12Z to 2026-11-25T14:30Z: {'claude-sonnet-5-5': 66}
- session `f958bd91-cb6c-4da3-8434-2ab81efb15bf`, `agent-a8629c3186e229a08`, general-purpose, "Process CodeRabbit round 1 on PR 3049", 2026-11-25T13:21Z to 2026-11-25T13:48Z: {'claude-sonnet-5-5': 60}
- session `f958bd91-cb6c-4da3-8434-2ab81efb15bf`, `agent-a8da8f4afdfcdabeb`, general-purpose, "Process review round 2 on PR 3049", 2026-11-25T13:42Z to 2026-11-25T14:11Z: {'claude-sonnet-5-5': 102}

## Owning-session windows (the assistant `model` lines of the session transcript in the window)
- #3002 round 2, 2026-11-23T14:21Z to 2026-11-23T14:40Z: {'claude-opus-5-5': 26}
- #3002 round 5, 2026-11-23T17:30Z to 2026-11-23T17:45Z: {'claude-opus-5-5': 27}
- #3002 round 6, 2026-11-23T17:45Z to 2026-11-23T17:55Z: {'claude-opus-5-5': 24}
- #3002 round 7, 2026-11-23T18:08Z to 2026-11-23T18:30Z: {'claude-opus-5-5': 27}
- #3049 round 4, 2026-11-25T16:00Z to 2026-11-25T16:25Z: {'claude-sonnet-5-5': 57}
- #3049 round 5, 2026-11-25T16:35Z to 2026-11-25T16:55Z: {'claude-sonnet-5-5': 59}
- #3049 round 6, 2026-11-25T17:05Z to 2026-11-25T17:20Z: {'claude-sonnet-5-5': 33}
- #3049 round 7, 2026-11-25T17:25Z to 2026-11-25T17:40Z: {'claude-sonnet-5-5': 18}
```
