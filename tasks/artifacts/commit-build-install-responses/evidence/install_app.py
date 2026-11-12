from pathlib import Path
import subprocess, plistlib, hashlib, json, datetime, os
root = Path('/Users/caishilin/Desktop/personal/SAG-Wiki')
source = root/'src-tauri/target/release/bundle/macos/SAG Wiki.app'
target = Path('/Applications/SAG Wiki.app')
data = Path('/Users/caishilin/Library/Application Support/com.sag.desktop')
report = Path('/tmp/sag-responses-install.json')
def run(*args):
    return subprocess.run(args, check=True, capture_output=True, text=True)
def digest_tree(path):
    digest = hashlib.sha256()
    for item in sorted(path.rglob('*')):
        if not item.is_symlink() and not item.is_file(): continue
        digest.update(str(item.relative_to(path)).encode()); digest.update(b'\0')
        if item.is_symlink(): digest.update(('link:'+os.readlink(item)).encode())
        else:
            with item.open('rb') as handle:
                while chunk := handle.read(1024*1024): digest.update(chunk)
        digest.update(b'\0')
    return digest.hexdigest()
def info(app): return plistlib.loads((app/'Contents/Info.plist').read_bytes())
new = info(source)
assert new['CFBundleIdentifier'] == 'com.sag.desktop' and new['CFBundleShortVersionString'] == '0.2.8'
run('codesign', '--verify', '--deep', '--strict', '--verbose=2', str(source))
assert subprocess.run(['pgrep','-x','sag-desktop'], capture_output=True).returncode == 1, 'App must be stopped'
assert not (data/'sag-service.json').exists(), 'Daily service must be stopped'
old = info(target)
new_build = json.loads(run(str(source/'Contents/Resources/bin/sag'),'--build-info').stdout)
old_build = json.loads(run(str(target/'Contents/Resources/bin/sag'),'--build-info').stdout)
assert new_build['build_id'] != old_build['build_id'], 'Expected updated build identity'
backup = Path('/Users/caishilin/Library/Application Support/SAG-Wiki-Backups')/(datetime.datetime.now().strftime('%Y%m%d-%H%M%S')+'.noindex')
backup.mkdir(mode=0o700)
backup_app = backup/'SAG Wiki.app'
backup_data = backup/'daily-data'
before = digest_tree(data)
run('ditto',str(data),str(backup_data))
assert digest_tree(backup_data) == before, 'Data backup differs'
target.rename(backup_app)
try:
    run('ditto',str(source),str(target))
    run('codesign','--verify','--deep','--strict','--verbose=2',str(target))
    app_hash = digest_tree(source)
    assert digest_tree(target) == app_hash, 'Installed bundle differs'
    assert json.loads(run(str(target/'Contents/Resources/bin/sag'),'--build-info').stdout) == new_build
    assert digest_tree(data) == before, 'Daily data changed'
except BaseException:
    if target.exists(): target.rename(backup/'failed-new-app.app')
    backup_app.rename(target)
    raise
result = {'installed_app':str(target),'version':new['CFBundleShortVersionString'],'build_number':new['CFBundleVersion'],'build_identity':new_build,'previous_build_identity':old_build,'backup_app':str(backup_app),'backup_data':str(backup_data),'daily_data_sha256':before,'daily_data_unchanged':True,'app_tree_sha256':app_hash,'installed_matches_built':True,'source_commit':run('git','-C',str(root),'rev-parse','HEAD').stdout.strip(),'notarized':False}
report.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n')
print(json.dumps(result,ensure_ascii=False,indent=2))
