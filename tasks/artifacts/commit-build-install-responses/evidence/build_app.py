import os,subprocess,time,json
from pathlib import Path
root=Path('/Users/caishilin/Desktop/personal/SAG-Wiki')
env=os.environ.copy()
env['SAG_DATA_DIR']=str(root/'.cache/macos-release-data')
started=time.time()
with open('/tmp/sag-responses-app-build.log','w') as log:
 result=subprocess.run(['npm','run','tauri','build','--','--bundles','app,dmg'],cwd=root,env=env,stdout=log,stderr=subprocess.STDOUT)
Path('/tmp/sag-responses-app-result.json').write_text(json.dumps({'returncode':result.returncode,'elapsed_seconds':round(time.time()-started,1),'data_dir':env['SAG_DATA_DIR']}))
