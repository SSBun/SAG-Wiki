from pathlib import Path
import subprocess,plistlib,hashlib,json,datetime,os
root=Path('/Users/caishilin/Desktop/personal/SAG-Wiki')
source=root/'src-tauri/target/release/bundle/macos/SAG Wiki.app'
target=Path('/Applications/SAG Wiki.app')
data=Path.home()/'Library/Application Support/com.sag.desktop'
report=Path('/tmp/sag-upstream-install-result.json')
def run(*args):
 return subprocess.run(args,check=True,capture_output=True,text=True)
def info(app):return plistlib.loads((app/'Contents/Info.plist').read_bytes())
def digest_tree(path):
 digest=hashlib.sha256()
 for item in sorted(path.rglob('*')):
  if item.is_symlink():value=('link:'+os.readlink(item)).encode()
  elif item.is_file():value=item.read_bytes()
  else:continue
  digest.update(str(item.relative_to(path)).encode());digest.update(b'\0');digest.update(value);digest.update(b'\0')
 return digest.hexdigest()
new=info(source)
assert new['CFBundleIdentifier']=='com.sag.desktop' and new['CFBundleShortVersionString']=='0.2.8'
run('codesign','--verify','--deep','--strict','--verbose=2',str(source))
running=subprocess.run(['pgrep','-x','sag-desktop'],capture_output=True,text=True)
assert running.returncode==1,'Close the running desktop before installation'
assert not (data/'sag-service.json').exists(),'Stop the daily service before the data backup'
old=info(target)
stamp=datetime.datetime.now().strftime('%Y%m%d-%H%M%S')
backup=Path.home()/'Library/Application Support/SAG-Wiki-Backups'/f'{stamp}.noindex'
backup.mkdir(parents=True,mode=0o700)
os.chmod(backup,0o700)
backup_app=backup/'SAG Wiki.app'
backup_data=backup/'daily-data'
before=digest_tree(data)
run('ditto',str(data),str(backup_data))
assert digest_tree(backup_data)==before,'Daily data backup mismatch'
target.rename(backup_app)
try:
 run('ditto',str(source),str(target))
 run('codesign','--verify','--deep','--strict','--verbose=2',str(target))
 assert digest_tree(target)==digest_tree(source),'Installed app bytes differ from source'
 build=json.loads(run(str(target/'Contents/Resources/bin/sag'),'--build-info').stdout)
 assert build['version']=='0.2.8' and build['channel']=='release'
 assert digest_tree(data)==before,'Daily data changed during installation'
except BaseException:
 if target.exists():target.rename(backup/'failed-new-app.app')
 backup_app.rename(target)
 raise
result={'installed_app':str(target),'old_version':old['CFBundleShortVersionString'],'version':new['CFBundleShortVersionString'],'build_number':new['CFBundleVersion'],'build_identity':build,'backup_app':str(backup_app),'backup_data':str(backup_data),'daily_data_hash_before':before,'daily_data_unchanged_after_install':True,'installed_matches_built_app':True}
report.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(result,ensure_ascii=False,indent=2))
