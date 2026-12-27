import 'dart:async';
import 'dart:io';

import 'package:audioplayers/audioplayers.dart';
import 'package:file_picker/file_picker.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:path_provider/path_provider.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:wakelock_plus/wakelock_plus.dart';

import 'clock.dart';
import 'neu.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  // draw behind the status and navigation bars, which stay visible
  await SystemChrome.setEnabledSystemUIMode(SystemUiMode.edgeToEdge);
  await SystemChrome.setPreferredOrientations([DeviceOrientation.portraitUp]);
  // the alarm must not stop the rain by taking the audio focus
  await AudioPlayer.global.setAudioContext(
    AudioContext(
      android: const AudioContextAndroid(audioFocus: AndroidAudioFocus.none),
      iOS: AudioContextIOS(category: AVAudioSessionCategory.playback),
    ),
  );
  final prefs = await SharedPreferences.getInstance();
  runApp(
    MaterialApp(
      debugShowCheckedModeBanner: false,
      theme: ThemeData(fontFamily: 'Geist'),
      home: Home(prefs),
    ),
  );
}

class Home extends StatefulWidget {
  const Home(this.prefs, {super.key});
  final SharedPreferences prefs;
  @override
  State<Home> createState() => _HomeState();
}

enum Screen { main, settings, meditate }

const names = ['Focus', 'Short break', 'Long break'];
const tracks = ['Rainfall', 'Brown noise', 'Ocean waves'];
const trackFiles = ['rain.wav', 'brown.wav', 'ocean.wav'];
// name, inhale, hold, exhale, hold (seconds)
const patterns = [
  ('Coherent', 5.5, 0.0, 5.5, 0.0),
  ('Box', 4.0, 4.0, 4.0, 4.0),
  ('4-7-8', 4.0, 7.0, 8.0, 0.0),
];

class _HomeState extends State<Home> {
  SharedPreferences get p => widget.prefs;
  final alarmPlayer = AudioPlayer(), noisePlayer = AudioPlayer();
  late final Timer ticker;
  late final List<int> minutes = [
    p.getInt('m0') ?? 25,
    p.getInt('m1') ?? 5,
    p.getInt('m2') ?? 15,
  ];
  late bool dark = p.getBool('dark') ?? false;
  late int face = p.getInt('face') ?? 0;
  late int track = p.getInt('track') ?? 0;
  late double volume = p.getDouble('volume') ?? .6;
  late int streak = p.getInt('streak') ?? 0;
  late int medMinutes = p.getInt('med') ?? 10;
  late String? alarm = p.getString('alarm');
  int mode = 0, done = 0, pattern = 0;
  late int total = minutes[0] * 60, left = total;
  DateTime? end, medEnd, medStart;
  bool playing = false, dnd = false;
  Screen screen = Screen.main;
  Skin get skin => dark ? Skin.dark : Skin.light;

  @override
  void initState() {
    super.initState();
    if (_today - (p.getInt('day') ?? 0) > 1) streak = 0;
    noisePlayer.setReleaseMode(ReleaseMode.loop);
    ticker = Timer.periodic(const Duration(milliseconds: 200), (_) => _tick());
  }

  @override
  void dispose() {
    ticker.cancel();
    alarmPlayer.dispose();
    noisePlayer.dispose();
    super.dispose();
  }

  int get _today {
    final n = DateTime.now();
    return DateTime.utc(n.year, n.month, n.day).millisecondsSinceEpoch ~/
        86400000;
  }

  int _secondsTo(DateTime t) =>
      (t.difference(DateTime.now()).inMilliseconds / 1000).ceil();

  void _tick() {
    final now = DateTime.now();
    if (end != null) {
      left = _secondsTo(end!);
      if (left <= 0) _finish();
    }
    if (medEnd != null && !now.isBefore(medEnd!)) {
      medEnd = null;
      _ring();
      _awake();
    }
    setState(() {});
  }

  void _finish() {
    end = null;
    if (mode == 0) {
      done++;
      if (p.getInt('day') != _today) {
        streak = _today - (p.getInt('day') ?? 0) == 1 ? streak + 1 : 1;
        p.setInt('day', _today);
        p.setInt('streak', streak);
      }
    }
    _setMode(mode != 0 ? 0 : (done % 4 == 0 ? 2 : 1));
    _ring();
  }

  void _ring() {
    if (dnd) return;
    alarmPlayer.play(
      alarm != null && File(alarm!).existsSync()
          ? DeviceFileSource(alarm!)
          : AssetSource('chime.wav'),
    );
  }

  // the screen stays on while a timer runs, so the alarm can ring
  void _awake() => WakelockPlus.toggle(enable: end != null || medEnd != null);

  void _setMode(int m) {
    mode = m;
    end = null;
    total = left = minutes[m] * 60;
    _awake();
  }

  void _toggle() {
    alarmPlayer.stop();
    end = end == null ? DateTime.now().add(Duration(seconds: left)) : null;
    _awake();
  }

  void _adjust(int seconds) {
    if (left + seconds < 60) seconds = left > 60 ? 60 - left : 0;
    total += seconds;
    left += seconds;
    end = end?.add(Duration(seconds: seconds));
  }

  Future<void> _noise() async {
    try {
      if (playing && !dnd) {
        await noisePlayer.stop();
        await noisePlayer.setReleaseMode(ReleaseMode.loop);
        await noisePlayer.play(AssetSource(trackFiles[track]), volume: volume);
      } else {
        await noisePlayer.stop();
      }
    } catch (e) {
      // show the reason instead of staying silent
      if (mounted) {
        ScaffoldMessenger.of(context)
            .showSnackBar(SnackBar(content: Text('Sound error: $e')));
      }
    }
  }

  Future<void> _pickAlarm() async {
    final path = (await FilePicker.pickFiles(type: FileType.audio))
        ?.files
        .single
        .path;
    if (path == null) return;
    final dir = await getApplicationDocumentsDirectory();
    final ext = path.split('.').last;
    alarm = (await File(path).copy('${dir.path}/alarm.$ext')).path;
    p.setString('alarm', alarm!);
    if (mounted) setState(() {});
  }

  // ---- layout: real phone widgets, sized from the screen (no fixed canvas)
  Widget _t(String s, double size, {Color? color, bool bold = true}) => Text(
    s,
    maxLines: 1,
    textAlign: TextAlign.center,
    style: TextStyle(
      fontSize: size,
      fontWeight: bold ? FontWeight.w500 : FontWeight.w400,
      color: color ?? skin.ink,
    ),
  );

  // shrinks the content instead of overflowing on small phones
  Widget _fit(Widget child) => FittedBox(fit: BoxFit.scaleDown, child: child);

  void _tap(FutureOr<void> Function() action) {
    action();
    setState(() {});
  }

  Widget _round(IconData icon, VoidCallback onTap, {double size = 44}) =>
      SizedBox(
        width: size,
        height: size,
        child: Neu(
          skin,
          radius: size / 2,
          onTap: () => _tap(onTap),
          child: Icon(icon, size: size * .5, color: skin.ink),
        ),
      );

  Widget _chip(
    String s,
    bool on,
    VoidCallback onTap, {
    double height = 44,
    double font = 15,
  }) => SizedBox(
    height: height,
    child: Neu(
      skin,
      radius: height / 2,
      filled: on,
      onTap: () => _tap(onTap),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 6),
        child: _fit(_t(s, font, color: on ? Colors.white : null)),
      ),
    ),
  );

  Widget _chipRow(List<Widget> chips) => Row(
    children: [
      for (final (i, c) in chips.indexed) ...[
        if (i > 0) const SizedBox(width: 8),
        Expanded(child: c),
      ],
    ],
  );

  Widget _slider(double value, ValueChanged<double> onChange) => SliderTheme(
    data: const SliderThemeData(
      trackHeight: 14,
      activeTrackColor: orange,
      thumbColor: peach,
    ),
    child: Slider(value: value, inactiveColor: skin.well, onChanged: onChange),
  );

  Widget _header() {
    final now = DateTime.now();
    final h = now.hour % 12 == 0 ? 12 : now.hour % 12;
    String two(int n) => n.toString().padLeft(2, '0');
    final date =
        '${two(now.day)}/${two(now.month)}   $h:${two(now.minute)} ${now.hour < 12 ? 'AM' : 'PM'}';
    return Column(
      children: [
        Row(
          children: [
            Expanded(
              child: Align(
                alignment: Alignment.centerLeft,
                child: _fit(
                  Text(
                    date,
                    style: const TextStyle(
                      fontSize: 22,
                      color: orange,
                      fontWeight: FontWeight.w500,
                    ),
                  ),
                ),
              ),
            ),
            _round(dark ? Icons.light_mode : Icons.dark_mode, () {
              dark = !dark;
              p.setBool('dark', dark);
            }),
            const SizedBox(width: 12),
            _round(Icons.tune, () => screen = Screen.settings),
          ],
        ),
        const SizedBox(height: 14),
        SizedBox(
          height: 68,
          child: Neu(
            skin,
            radius: 34,
            pressed: true,
            child: Padding(
              padding: const EdgeInsets.only(left: 24, right: 12),
              child: Row(
                children: [
                  Expanded(
                    child: Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        _t('Current block', 12, color: skin.dim, bold: false),
                        _t(
                          'S.${two(done + 1)}  ${['DEEP', 'BREAK', 'LONG'][mode]}',
                          21,
                        ),
                      ],
                    ),
                  ),
                  _round(Icons.replay, () => _setMode(mode)),
                  const SizedBox(width: 10),
                  _round(Icons.skip_next, () {
                    if (mode == 0) done++;
                    _setMode(mode != 0 ? 0 : (done % 4 == 0 ? 2 : 1));
                  }),
                ],
              ),
            ),
          ),
        ),
      ],
    );
  }

  Widget _clock() => Column(
    children: [
      Expanded(
        child: Center(
          child: AspectRatio(
            aspectRatio: 440 / 216,
            child: FittedBox(
              child: SizedBox(
                width: 440,
                height: 216,
                child: Stack(
                  alignment: Alignment.center,
                  children: [
                    if (face == 0)
                      SizedBox(
                        width: 204,
                        height: 204,
                        child: Neu(skin, radius: 102),
                      )
                    else
                      Positioned.fill(
                        child: Neu(skin, radius: 44, pressed: true),
                      ),
                    Positioned.fill(
                      child: CustomPaint(
                        painter: ClockPainter(skin, face, total, left),
                      ),
                    ),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
      const SizedBox(height: 10),
      _chipRow([
        for (final (i, n) in ['Analog', 'LED', 'Dots', 'Big', 'Flip'].indexed)
          _chip(
            n,
            face == i,
            () {
              face = i;
              p.setInt('face', i);
            },
            height: 36,
            font: 14,
          ),
      ]),
    ],
  );

  Widget _focusBar() => Row(
    children: [
      _round(Icons.remove, () => _adjust(-300), size: 60),
      const SizedBox(width: 14),
      Expanded(
        child: SizedBox(
          height: 64,
          child: Neu(
            skin,
            radius: 32,
            filled: end != null,
            pressed: end == null,
            onTap: () => _tap(_toggle),
            child: _fit(
              _t(
                end != null
                    ? (mode == 0 ? 'focusing · deep work' : 'on a break')
                    : (left < total
                          ? 'resume'
                          : (mode == 0 ? 'start focus' : 'start break')),
                17,
                color: end != null ? Colors.white : null,
              ),
            ),
          ),
        ),
      ),
      const SizedBox(width: 14),
      _round(Icons.add, () => _adjust(300), size: 60),
    ],
  );

  Widget _player() => Neu(
    skin,
    radius: 34,
    child: Padding(
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 10),
      child: LayoutBuilder(
        builder: (context, box) => _fit(
          SizedBox(
            width: box.maxWidth,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                _t(tracks[track], 20),
                _t('ambience', 13, color: skin.dim, bold: false),
                const SizedBox(height: 16),
                _fit(
                  Row(
                    mainAxisSize: MainAxisSize.min,
                    children: [
                      for (final (i, item) in [
                        (Icons.skip_previous, 2),
                        (playing ? Icons.pause : Icons.play_arrow, 0),
                        (Icons.skip_next, 1),
                      ].indexed) ...[
                        if (i > 0) const SizedBox(width: 12),
                        _round(item.$1, () {
                          if (item.$2 == 0) {
                            playing = !playing;
                          } else {
                            track = (track + item.$2) % 3;
                            p.setInt('track', track);
                          }
                          _noise();
                        }, size: item.$2 == 0 ? 60 : 48),
                      ],
                    ],
                  ),
                ),
                const SizedBox(height: 10),
                _slider(
                  volume,
                  (v) => setState(() {
                    volume = v;
                    noisePlayer.setVolume(v);
                    p.setDouble('volume', v);
                  }),
                ),
                _t(
                  'volume ${(volume * 100).round()}%',
                  13,
                  color: skin.dim,
                  bold: false,
                ),
              ],
            ),
          ),
        ),
      ),
    ),
  );

  Widget _tile(List<Widget> children, {VoidCallback? onTap}) => Expanded(
    child: SizedBox(
      width: double.infinity,
      child: Neu(
        skin,
        radius: 28,
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.all(6),
          child: _fit(
            Column(mainAxisSize: MainAxisSize.min, children: children),
          ),
        ),
      ),
    ),
  );

  Widget _mainScreen() => Column(
    children: [
      _header(),
      const SizedBox(height: 16),
      Expanded(flex: 10, child: _clock()),
      const SizedBox(height: 18),
      _focusBar(),
      const SizedBox(height: 18),
      Expanded(
        flex: 11,
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Expanded(flex: 2, child: _player()),
            const SizedBox(width: 14),
            Expanded(
              child: Column(
                children: [
                  _tile([
                    _t(dnd ? 'Muted' : 'Do not disturb', 13),
                    Switch(
                      value: dnd,
                      activeTrackColor: orange,
                      onChanged: (v) => setState(() {
                        dnd = v;
                        if (v) alarmPlayer.stop();
                        _noise();
                      }),
                    ),
                  ]),
                  const SizedBox(height: 12),
                  _tile([
                    _t('$streak', 24),
                    _t('day streak', 12, color: skin.dim, bold: false),
                  ]),
                  const SizedBox(height: 12),
                  _tile([
                    const Icon(Icons.self_improvement, size: 34, color: orange),
                    _t('Meditate', 13),
                  ], onTap: () => setState(() => screen = Screen.meditate)),
                ],
              ),
            ),
          ],
        ),
      ),
    ],
  );

  Widget _settings() => ListView(
    children: [
      _t('Settings', 26),
      const SizedBox(height: 24),
      for (var i = 0; i < 3; i++) ...[
        Row(
          children: [
            Expanded(
              child: _chip(names[i], mode == i, () {
                _setMode(i);
                screen = Screen.main;
              }),
            ),
            const SizedBox(width: 14),
            for (final step in [-1, 1]) ...[
              if (step > 0)
                SizedBox(width: 72, child: _t('${minutes[i]} min', 16)),
              _round(step < 0 ? Icons.remove : Icons.add, () {
                minutes[i] = (minutes[i] + step).clamp(1, 99);
                p.setInt('m$i', minutes[i]);
                if (i == mode && end == null) _setMode(i);
              }),
            ],
          ],
        ),
        const SizedBox(height: 16),
      ],
      const SizedBox(height: 10),
      _t(
        alarm == null ? 'Alarm: default chime' : 'Alarm: my own sound',
        15,
        color: skin.dim,
      ),
      const SizedBox(height: 14),
      _chip('Choose my own sound', false, _pickAlarm, height: 54),
      const SizedBox(height: 14),
      _chip('Use default chime', false, () {
        alarm = null;
        p.remove('alarm');
      }, height: 54),
      const SizedBox(height: 14),
      _chipRow([
        _chip('Test', false, () {
          final muted = dnd;
          dnd = false;
          _ring();
          dnd = muted;
        }, height: 54),
        _chip('Stop', false, alarmPlayer.stop, height: 54),
      ]),
      const SizedBox(height: 28),
      _chip('Done', false, () => screen = Screen.main, height: 54),
    ],
  );

  Widget _meditation() {
    final idle = medEnd == null;
    final (_, inh, h1, exh, h2) = patterns[pattern];
    final x = idle
        ? 0.0
        : (DateTime.now().difference(medStart!).inMilliseconds / 1000) %
              (inh + h1 + exh + h2);
    final (word, size) = idle
        ? ('ready', .3)
        : x < inh
        ? ('inhale', x / inh)
        : x < inh + h1
        ? ('hold', 1.0)
        : x < inh + h1 + exh
        ? ('exhale', 1 - (x - inh - h1) / exh)
        : ('hold', 0.0);
    // 4-7-8 stays at four breaths
    final length = pattern == 2 ? 76 : medMinutes * 60;
    final rest = idle ? length : _secondsTo(medEnd!);
    return Column(
      children: [
        _t('Meditation', 26),
        const SizedBox(height: 18),
        _chipRow([
          for (var i = 0; i < 3; i++)
            _chip(patterns[i].$1, pattern == i, () {
              if (idle) pattern = i;
            }),
        ]),
        const SizedBox(height: 12),
        SizedBox(
          height: 40,
          child: pattern == 2
              ? Center(
                  child: _t('4 breaths, about 1 minute', 14, color: skin.dim),
                )
              : _chipRow([
                  for (final m in [3, 5, 10, 20, 45])
                    _chip('${m}m', medMinutes == m, () {
                      if (idle) {
                        medMinutes = m;
                        p.setInt('med', m);
                      }
                    }, height: 40),
                ]),
        ),
        Expanded(
          child: Padding(
            padding: const EdgeInsets.all(12),
            child: Center(
              child: FittedBox(
                child: SizedBox(
                  width: 330,
                  height: 330,
                  child: Stack(
                    alignment: Alignment.center,
                    children: [
                      Positioned.fill(
                        child: Neu(skin, radius: 165, pressed: true),
                      ),
                      SizedBox(
                        width: 140 + 130 * size,
                        height: 140 + 130 * size,
                        child: Neu(skin, radius: 70 + 65 * size),
                      ),
                      Positioned.fill(
                        child: CustomPaint(painter: _Glow(20 + 40 * size)),
                      ),
                    ],
                  ),
                ),
              ),
            ),
          ),
        ),
        _t(word, 30),
        _t(
          '${rest ~/ 60}:${(rest % 60).toString().padLeft(2, '0')}',
          22,
          color: skin.dim,
          bold: false,
        ),
        const SizedBox(height: 6),
        _t('Stop if you feel dizzy.', 13, color: skin.dim, bold: false),
        const SizedBox(height: 16),
        _chip(
          idle ? 'Start' : 'Stop',
          false,
          () {
            medStart = DateTime.now();
            medEnd = idle ? medStart!.add(Duration(seconds: length)) : null;
            _awake();
          },
          height: 58,
          font: 17,
        ),
        const SizedBox(height: 12),
        _chip('Back', false, () => screen = Screen.main, height: 50),
      ],
    );
  }

  @override
  Widget build(BuildContext context) {
    final icons = dark ? Brightness.light : Brightness.dark;
    return AnnotatedRegion<SystemUiOverlayStyle>(
      // see-through system bars: the app colour runs from the very top to the bottom
      value: SystemUiOverlayStyle(
        statusBarColor: Colors.transparent,
        statusBarIconBrightness: icons,
        statusBarBrightness: dark ? Brightness.dark : Brightness.light,
        systemNavigationBarColor: Colors.transparent,
        systemNavigationBarIconBrightness: icons,
        systemNavigationBarContrastEnforced: false,
      ),
      child: PopScope(
        // the phone's back button returns to the timer
        canPop: screen == Screen.main,
        onPopInvokedWithResult: (didPop, _) {
          if (!didPop) setState(() => screen = Screen.main);
        },
        child: Scaffold(
          backgroundColor: skin.bg,
          body: SafeArea(
            child: LayoutBuilder(
              builder: (context, box) {
                final page = Padding(
                  padding: const EdgeInsets.fromLTRB(18, 12, 18, 14),
                  child: switch (screen) {
                    Screen.main => _mainScreen(),
                    Screen.settings => _settings(),
                    Screen.meditate => _meditation(),
                  },
                );
                // very short screens scroll instead of squeezing everything
                return Center(
                  child: ConstrainedBox(
                    constraints: const BoxConstraints(maxWidth: 480),
                    child: box.maxHeight < 660
                        ? SingleChildScrollView(
                            child: SizedBox(height: 660, child: page),
                          )
                        : page,
                  ),
                );
              },
            ),
          ),
        ),
      ),
    );
  }
}

class _Glow extends CustomPainter {
  _Glow(this.radius);
  final double radius;

  @override
  void paint(Canvas canvas, Size s) {
    for (var i = 0; i < 10; i++) {
      canvas.drawCircle(
        s.center(Offset.zero),
        radius * (1.5 - i * .11),
        Paint()..color = orange.withValues(alpha: .06 + .035 * i),
      );
    }
  }

  @override
  bool shouldRepaint(_Glow old) => old.radius != radius;
}
