#!/bin/sh
# Builds Hollow Hours for Android (arm64 + older 32-bit phones) with today's tools:
#   1. the game as a shared library (cargo-ndk)
#   2. miniquad's own Java activity, compiled to classes.dex (javac + d8)
#   3. packed, aligned and signed with the Android SDK's aapt2, zipalign and apksigner
# Needs ANDROID_HOME (with build-tools and a platform), an NDK (ANDROID_NDK_HOME), a JDK and `cargo install cargo-ndk`.
# HH_KEYSTORE=path signs with your own key (otherwise a new debug key is made).
# HH_QUEST=1 builds the Meta Quest version instead (6.1): arm64 only, starts in VR, with the Khronos OpenXR loader
# (from Maven Central) next to the game -> Hollow-Hours-Quest.apk.
set -e
QUEST=${HH_QUEST:-}
# Quest: Android 10 (29) minimum, targets 32 (what Quest OS runs). Phones: 26 / 34.
if [ -n "$QUEST" ]; then MIN_SDK=29; TARGET_SDK=32; else MIN_SDK=26; TARGET_SDK=34; fi
OPENXR_LOADER=1.1.63
cd "$(dirname "$0")/.."
PKG=io.github.jdj212223_ctrl.hollowhours
SDK=${ANDROID_HOME:-$ANDROID_SDK_ROOT}
BT=$(ls -d "$SDK"/build-tools/* | sort -V | tail -1)
PLATFORM=$(ls -d "$SDK"/platforms/android-* | sort -V | tail -1)
echo "build-tools: $BT  platform: $PLATFORM"
OUT=target/apk${QUEST:+-quest}
rm -rf "$OUT"
mkdir -p "$OUT/java/main" "$OUT/java/quad_native" "$OUT/classes" "$OUT/lib/arm64-v8a"
MANIFEST=android/AndroidManifest.xml
APK=Hollow-Hours-Android.apk

# 1. The game.
if [ -n "$QUEST" ]; then
  cargo ndk -t arm64-v8a -P 29 build --release --example hollowhours_android
  cp target/aarch64-linux-android/release/examples/libhollowhours_android.so "$OUT/lib/arm64-v8a/libhollowhours.so"
  # The Khronos OpenXR loader for Android (it finds the Quest's own runtime).
  curl -sSfL --retry 6 --retry-delay 10 --retry-all-errors -o "$OUT/loader.aar" "https://repo1.maven.org/maven2/org/khronos/openxr/openxr_loader_for_android/$OPENXR_LOADER/openxr_loader_for_android-$OPENXR_LOADER.aar"
  unzip -p "$OUT/loader.aar" jni/arm64-v8a/libopenxr_loader.so > "$OUT/lib/arm64-v8a/libopenxr_loader.so"
  MANIFEST=android/AndroidManifest.quest.xml
  APK=Hollow-Hours-Quest.apk
else
  mkdir -p "$OUT/lib/armeabi-v7a"
  cargo ndk -t arm64-v8a -t armeabi-v7a -P 26 build --release --example hollowhours_android
  cp target/aarch64-linux-android/release/examples/libhollowhours_android.so "$OUT/lib/arm64-v8a/libhollowhours.so"
  cp target/armv7-linux-androideabi/release/examples/libhollowhours_android.so "$OUT/lib/armeabi-v7a/libhollowhours.so"
fi

# 2. miniquad's Java activity (from the miniquad version this game uses).
MQ=$(dirname "$(cargo metadata --format-version 1 | python3 -c "import json,sys; print([p['manifest_path'] for p in json.load(sys.stdin)['packages'] if p['name']=='miniquad'][0])")")
sed -e "s/TARGET_PACKAGE_NAME/$PKG/" -e 's/LIBRARY_NAME/hollowhours/' -e '/\/\/%/d' "$MQ/java/MainActivity.java" > "$OUT/java/main/MainActivity.java"
cp "$MQ/java/QuadNative.java" "$OUT/java/quad_native/"
javac --release 11 -cp "$PLATFORM/android.jar" -d "$OUT/classes" "$OUT/java/quad_native/QuadNative.java" "$OUT/java/main/MainActivity.java"
"$BT/d8" --release --lib "$PLATFORM/android.jar" --min-api 26 --output "$OUT" $(find "$OUT/classes" -name '*.class')

# 3. Pack, align, sign.
"$BT/aapt2" compile --dir android/res -o "$OUT/res.zip"
"$BT/aapt2" link -o "$OUT/base.apk" -I "$PLATFORM/android.jar" --manifest "$MANIFEST" "$OUT/res.zip" \
  --min-sdk-version $MIN_SDK --target-sdk-version $TARGET_SDK --version-code 61 --version-name 6.1
(cd "$OUT" && zip -q base.apk classes.dex && zip -qr base.apk lib)
"$BT/zipalign" -f -p 4 "$OUT/base.apk" "$OUT/aligned.apk"
KS=${HH_KEYSTORE:-$OUT/debug.keystore}
[ -f "$KS" ] || keytool -genkeypair -keystore "$KS" -storepass android -keypass android -alias hh -keyalg RSA -keysize 2048 \
  -validity 10000 -dname "CN=Hollow Hours" >/dev/null 2>&1
"$BT/apksigner" sign --ks "$KS" --ks-pass pass:android --key-pass pass:android --out "$APK" "$OUT/aligned.apk"
"$BT/apksigner" verify "$APK"
echo "built $APK"
