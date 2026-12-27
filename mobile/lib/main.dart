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
  // full screen: hide the status and navigation bars (swipe to show them)
  await SystemChrome.setEnabledSystemUIMode(SystemUiMode.immersiveSticky);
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

  // ---- layout helpers: the same 580-wide design grid as the desktop app
  Widget _at(double x, double y, double w, double h, Widget child) =>
      Positioned(left: x - 100, top: y - 80, width: w, height: h, child: child);

  Widget _t(String s, double size, {Color? color, bool bold = true}) => Text(
    s,
    maxLines: 1,
    style: TextStyle(
      fontSize: size,
      fontWeight: bold ? FontWeight.w500 : FontWeight.w400,
      color: color ?? skin.ink,
    ),
  );

  Widget _label(
    double x,
    double y,
    String s,
    double size, {
    Color? color,
    bool bold = true,
  }) => _at(
    x - 150,
    y - 25,
    300,
    50,
    Center(
      child: _t(s, size, color: color, bold: bold),
    ),
  );

  Widget _round(
    double x,
    double y,
    double r,
    IconData icon,
    VoidCallback onTap,
  ) => _at(
    x - r,
    y - r,
    r * 2,
    r * 2,
    Neu(
      skin,
      radius: r,
      onTap: () {
        onTap();
        setState(() {});
      },
      child: Icon(icon, size: r, color: skin.ink),
    ),
  );

  Widget _chip(
    double x,
    double y,
    double w,
    double h,
    String s,
    bool on,
    VoidCallback onTap,
  ) => _at(
    x,
    y,
    w,
    h,
    Neu(
      skin,
      radius: h / 2,
      filled: on,
      onTap: () {
        onTap();
        setState(() {});
      },
      child: _t(s, s == 'Analog' ? 16 : 19, color: on ? Colors.white : null),
    ),
  );

  Widget _slider(double y, double value, ValueChanged<double> onChange) => _at(
    130,
    y,
    280,
    44,
    SliderTheme(
      data: const SliderThemeData(
        trackHeight: 22,
        activeTrackColor: orange,
        thumbColor: peach,
      ),
      child: Slider(
        value: value,
        inactiveColor: skin.well,
        onChanged: onChange,
      ),
    ),
  );

  List<Widget> _mainScreen() {
    final now = DateTime.now();
    final h = now.hour % 12 == 0 ? 12 : now.hour % 12;
    String two(int n) => n.toString().padLeft(2, '0');
    return [
      _at(110, 90, 500, 533, Neu(skin, radius: 76)),
      _at(130, 110, 460, 188, Neu(skin, radius: 56)),
      _at(
        160,
        134,
        260,
        44,
        Text(
          '${two(now.day)}/${two(now.month)}   $h:${two(now.minute)} ${now.hour < 12 ? 'AM' : 'PM'}',
          style: const TextStyle(
            fontSize: 29,
            color: orange,
            fontWeight: FontWeight.w500,
          ),
        ),
      ),
      _round(499, 156, 23, dark ? Icons.light_mode : Icons.dark_mode, () {
        dark = !dark;
        p.setBool('dark', dark);
      }),
      _round(553, 156, 23, Icons.tune, () => screen = Screen.settings),
      _at(144, 198, 432, 80, Neu(skin, radius: 40, pressed: true)),
      _at(
        175,
        208,
        220,
        24,
        _t('Current block', 16, color: skin.dim, bold: false),
      ),
      _at(
        175,
        232,
        240,
        40,
        _t('S.${two(done + 1)}  ${['DEEP', 'BREAK', 'LONG'][mode]}', 29),
      ),
      _round(485, 238, 27, Icons.replay, () => _setMode(mode)),
      _round(545, 238, 27, Icons.skip_next, () {
        if (mode == 0) done++;
        _setMode(mode != 0 ? 0 : (done % 4 == 0 ? 2 : 1));
      }),
      if (face == 0)
        _at(258, 326, 204, 204, Neu(skin, radius: 102))
      else
        _at(140, 322, 440, 208, Neu(skin, radius: 44, pressed: true)),
      _at(
        140,
        322,
        440,
        208,
        CustomPaint(painter: ClockPainter(skin, face, total, left)),
      ),
      for (final (i, n) in ['Analog', 'LED', 'Dots', 'Big', 'Flip'].indexed)
        _chip(150 + i * 86, 554, 76, 40, n, face == i, () {
          face = i;
          p.setInt('face', i);
        }),
      _at(110, 648, 500, 125, Neu(skin, radius: 62)),
      _round(169, 711, 39, Icons.remove, () => _adjust(-300)),
      _round(551, 711, 39, Icons.add, () => _adjust(300)),
      _at(
        222,
        672,
        276,
        78,
        Neu(
          skin,
          radius: 39,
          filled: end != null,
          pressed: end == null,
          onTap: () => setState(_toggle),
          child: _t(
            end != null
                ? (mode == 0 ? 'focusing · deep work' : 'on a break')
                : (left < total
                      ? 'resume'
                      : (mode == 0 ? 'start focus' : 'start break')),
            21,
            color: end != null ? Colors.white : null,
          ),
        ),
      ),
      _at(110, 824, 318, 366, Neu(skin, radius: 66)),
      _label(269, 885, tracks[track], 26),
      _label(269, 920, 'ambience', 17, color: skin.dim, bold: false),
      for (final (x, icon, step) in [
        (195.0, Icons.skip_previous, 2),
        (343.0, Icons.skip_next, 1),
      ])
        _round(x, 1010, 32, icon, () {
          track = (track + step) % 3;
          p.setInt('track', track);
          _noise();
        }),
      _round(269, 1010, 38, playing ? Icons.pause : Icons.play_arrow, () {
        playing = !playing;
        _noise();
      }),
      _slider(
        1075,
        volume,
        (v) => setState(() {
          volume = v;
          noisePlayer.setVolume(v);
          p.setDouble('volume', v);
        }),
      ),
      _label(
        269,
        1145,
        'volume ${(volume * 100).round()}%',
        17,
        color: skin.dim,
        bold: false,
      ),
      for (final y in [824.0, 952.0, 1080.0]) _at(466, y, 144, 110, Neu(skin)),
      _label(538, 850, dnd ? 'Muted' : 'Do not disturb', 16),
      _at(
        503,
        872,
        70,
        42,
        Switch(
          value: dnd,
          activeTrackColor: orange,
          onChanged: (v) => setState(() {
            dnd = v;
            if (v) alarmPlayer.stop();
            _noise();
          }),
        ),
      ),
      _label(538, 996, '$streak', 32),
      _label(538, 1038, 'day streak', 15, color: skin.dim, bold: false),
      _at(
        466,
        1080,
        144,
        110,
        GestureDetector(
          behavior: HitTestBehavior.opaque,
          onTap: () => setState(() => screen = Screen.meditate),
          child: Column(
            mainAxisAlignment: MainAxisAlignment.center,
            children: [
              const Icon(Icons.self_improvement, size: 46, color: orange),
              _t('Meditate', 18),
            ],
          ),
        ),
      ),
    ];
  }

  List<Widget> _settings() => [
    _at(110, 90, 500, 1100, Neu(skin, radius: 76)),
    _label(360, 160, 'Settings', 32),
    for (var i = 0; i < 3; i++) ...[
      _chip(140, 225.0 + i * 100, 200, 60, names[i], mode == i, () {
        _setMode(i);
        screen = Screen.main;
      }),
      for (final (x, step) in [(390.0, -1), (550.0, 1)])
        _round(x, 255.0 + i * 100, 28, step < 0 ? Icons.remove : Icons.add, () {
          minutes[i] = (minutes[i] + step).clamp(1, 99);
          p.setInt('m$i', minutes[i]);
          if (i == mode && end == null) _setMode(i);
        }),
      _label(470, 255.0 + i * 100, '${minutes[i]} min', 22),
    ],
    _label(
      360,
      560,
      alarm == null ? 'Alarm: default chime' : 'Alarm: my own sound',
      20,
      color: skin.dim,
    ),
    _chip(160, 600, 400, 70, 'Choose my own sound', false, _pickAlarm),
    _chip(160, 695, 400, 70, 'Use default chime', false, () {
      alarm = null;
      p.remove('alarm');
    }),
    _chip(160, 790, 190, 70, 'Test', false, () {
      final muted = dnd;
      dnd = false;
      _ring();
      dnd = muted;
    }),
    _chip(370, 790, 190, 70, 'Stop', false, alarmPlayer.stop),
    _chip(230, 1070, 260, 72, 'Done', false, () => screen = Screen.main),
  ];

  List<Widget> _meditation() {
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
    final r = 70 + 65 * size;
    return [
      _at(110, 90, 500, 1100, Neu(skin, radius: 76)),
      _label(360, 160, 'Meditation', 34),
      for (var i = 0; i < 3; i++)
        _chip(140 + i * 150, 215, 140, 58, patterns[i].$1, pattern == i, () {
          if (idle) pattern = i;
        }),
      if (pattern == 2)
        _label(360, 325, '4 breaths, about 1 minute', 18, color: skin.dim)
      else
        for (final (i, m) in [3, 5, 10, 20, 45].indexed)
          _chip(140 + i * 90, 298, 80, 54, '${m}m', medMinutes == m, () {
            if (idle) {
              medMinutes = m;
              p.setInt('med', m);
            }
          }),
      _at(195, 400, 330, 330, Neu(skin, radius: 165, pressed: true)),
      _at(360 - r, 565 - r, r * 2, r * 2, Neu(skin, radius: r)),
      _at(195, 400, 330, 330, CustomPaint(painter: _Glow(20 + 40 * size))),
      _label(360, 785, word, 40),
      _label(
        360,
        845,
        '${rest ~/ 60}:${(rest % 60).toString().padLeft(2, '0')}',
        28,
        color: skin.dim,
        bold: false,
      ),
      _label(
        360,
        900,
        'Stop if you feel dizzy.',
        17,
        color: skin.dim,
        bold: false,
      ),
      _chip(200, 945, 320, 80, idle ? 'Start' : 'Stop', false, () {
        medStart = DateTime.now();
        medEnd = idle ? medStart!.add(Duration(seconds: length)) : null;
        _awake();
      }),
      _chip(230, 1065, 260, 72, 'Back', false, () => screen = Screen.main),
    ];
  }

  @override
  Widget build(BuildContext context) => Scaffold(
    backgroundColor: skin.bg,
    body: SafeArea(
      child: Center(
        child: FittedBox(
          child: SizedBox(
            width: 520,
            height: 1130,
            child: Stack(
              children: switch (screen) {
                Screen.main => _mainScreen(),
                Screen.settings => _settings(),
                Screen.meditate => _meditation(),
              },
            ),
          ),
        ),
      ),
    ),
  );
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
