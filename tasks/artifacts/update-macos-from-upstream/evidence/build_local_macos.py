from pathlib import Path
import json,subprocess,time,os
root=Path('/Users/caishilin/Desktop/personal/SAG-Wiki')
first=Path('/tmp/sag-upstream-build-result.json')
while not first.exists():
    time.sleep(1)
previous=json.loads(first.read_text())
result=Path('/tmp/sag-upstream-local-build-result.json')
if previous['returncode']:
    result.write_text(json.dumps({'returncode':previous['returncode'],'blocked_by_first_build':True}))
    raise SystemExit(previous['returncode'])
local_data=root/'.cache/macos-release-data'
local_data.mkdir(parents=True,exist_ok=True,mode=0o700)
environment=os.environ.copy()
environment['SAG_DATA_DIR']=str(local_data)
started=time.time()
with Path('/tmp/sag-upstream-local-build.log').open('w') as output:
    output.write('SAG_DATA_DIR='+str(local_data)+'\n');output.flush()
    process=subprocess.run(['npm','run','tauri','build','--','--bundles','app,dmg'],cwd=root,env=environment,stdout=output,stderr=subprocess.STDOUT)
result.write_text(json.dumps({'returncode':process.returncode,'elapsed_seconds':round(time.time()-started,1),'data_dir':str(local_data)}))
