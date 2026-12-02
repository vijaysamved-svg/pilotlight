#!/usr/bin/env bash
# App-specific installer and package assertions retained alongside shared packaging lint.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

for want in '<UIRef Id="PilotlightUI" />' 'Value="InstallDirDlg"' '<Property Id="WIXUI_INSTALLDIR" Value="INSTALLFOLDER" />' \
    'Key="Software\PilotLight" Name="InstallFolder"' 'Value="LaunchPilotlight"'; do
  grep -qF "$want" packaging/windows/pilotlight.wxs || { echo "::error::pilotlight.wxs lost: $want" >&2; exit 1; }
done
grep -qF '<DialogRef Id="ExitDialog" />' packaging/windows/pilotlight.wxs \
  || { echo "::error::ExitDialog is not referenced; installs and removes end without a completion dialog" >&2; exit 1; }

python3 - <<'PYEOF'
import yaml
manifests = []
for name in ("com.deskpilot.pilotlight.yml", "com.deskpilot.pilotlight.bundle.yml"):
    with open("packaging/linux/flatpak/" + name) as source:
        manifest = yaml.safe_load(source)
    assert manifest["id"] == "com.deskpilot.pilotlight" and manifest["command"] == "pilotlight", name
    # Without this talk-name the sandbox hides the accessibility bus and Orca cannot see the app.
    assert "--talk-name=org.a11y.Bus" in manifest["finish-args"], f"{name} lost --talk-name=org.a11y.Bus"
    # Without the host's cursor themes the pointer vanishes on Wayland once a tool hides it (#1657).
    xcursor = [a for a in manifest["finish-args"] if a.startswith("--env=XCURSOR_PATH=")]
    assert xcursor == ["--env=XCURSOR_PATH=~/.icons:/run/host/user-share/icons:/run/host/share/icons:/app/share/icons:/usr/share/icons:/usr/share/runtime/share/icons:~/.cursors"], f"{name}: XCURSOR_PATH is {xcursor}"
    manifests.append(manifest)
for key in ("runtime", "runtime-version", "sdk", "finish-args"):
    assert manifests[0][key] == manifests[1][key], f"Flatpak manifests disagree on {key}"
print("PilotLight package identity ok")
PYEOF

# The macOS bundle must declare only file types PilotLight can open. It used to carry PilotPhoto's
# `.pcraft` document type and imported PSB/QOI declarations, so Launch Services typed PilotPhoto
# documents as PilotLight's and `.pcraft` had three claimant apps (issue #1951). plistlib parses the
# template as a property list too, which is the syntax check package.sh's `plutil -lint` repeats on
# the substituted file.
python3 - <<'PYEOF'
import plistlib
with open("packaging/macos/Info.plist.in", "rb") as source:
    plist = plistlib.load(source)
for key, value in {
    "CFBundleIdentifier": "com.deskpilot.pilotlight",
    "CFBundleExecutable": "PilotLight",
    "CFBundleIconFile": "PilotLight",
    "LSMinimumSystemVersion": "11.0",
}.items():
    assert plist.get(key) == value, f"Info.plist {key}: {plist.get(key)!r}, expected {value!r}"
for key in ("CFBundleShortVersionString", "CFBundleVersion", "PilotLightVersion", "PilotLightBuildCommit"):
    assert plist.get(key), f"Info.plist lost {key}"
declared = set()
for section in ("UTExportedTypeDeclarations", "UTImportedTypeDeclarations"):
    for entry in plist.get(section, []):
        tags = entry.get("UTTypeTagSpecification", {})
        declared.update(tags.get("public.filename-extension", []))
        declared.update(tags.get("public.mime-type", []))
        declared.add(entry.get("UTTypeIdentifier", ""))
unsupported = {name.lower() for name in declared} & {
    "pcraft",
    "psb",
    "qoi",
    "application/x-pilotlight",
    "com.deskpilot.pilotlight.document",
    "com.deskpilot.pilotlight.qoi",
    "com.adobe.photoshop-large-image",
}
assert not unsupported, f"Info.plist declares types PilotLight cannot open: {sorted(unsupported)}"
print("PilotLight macOS bundle types ok")
PYEOF
