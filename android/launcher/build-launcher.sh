#!/bin/sh
# Builds HH Launcher (Hollow-Hours-Launcher.apk): plain Java, no libraries. Needs ANDROID_HOME and a JDK.
set -e
cd "$(dirname "$0")"
SDK=${ANDROID_HOME:-$ANDROID_SDK_ROOT}
BT=$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)
PLATFORM=$(ls -d "$SDK"/platforms/android-* | sort -V | tail -1)
OUT=../../target/launcher
rm -rf "$OUT"; mkdir -p "$OUT/classes"
javac --release 11 -cp "$PLATFORM/android.jar" -d "$OUT/classes" $(find src -name '*.java')
"$BT/d8" --release --lib "$PLATFORM/android.jar" --min-api 26 --output "$OUT" $(find "$OUT/classes" -name '*.class')
"$BT/aapt2" link -o "$OUT/base.apk" -I "$PLATFORM/android.jar" --manifest AndroidManifest.xml --min-sdk-version 26 --target-sdk-version 34
(cd "$OUT" && zip -q base.apk classes.dex)
"$BT/zipalign" -f -p 4 "$OUT/base.apk" "$OUT/aligned.apk"
KS=${HH_KEYSTORE:-$OUT/debug.keystore}
[ -f "$KS" ] || keytool -genkeypair -keystore "$KS" -storepass android -keypass android -alias hh -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Hollow Hours" >/dev/null 2>&1
"$BT/apksigner" sign --ks "$KS" --ks-pass pass:android --key-pass pass:android --out ../../Hollow-Hours-Launcher.apk "$OUT/aligned.apk"
"$BT/apksigner" verify ../../Hollow-Hours-Launcher.apk
