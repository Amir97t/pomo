# Pomo (Android / iOS)

Build on your own computer (needs the Flutter SDK):

    flutter create --platforms=android,ios --org com.example .
    flutter pub get
    dart run flutter_launcher_icons
    flutter build apk --release        # Android
    flutter build ios --release        # iOS: needs a Mac with Xcode and an Apple account

Or push this folder to a GitHub repository: the workflow builds the APK (Actions > build > pomo-apk).
The iOS job only checks that the app compiles; it does not produce an installable file.
