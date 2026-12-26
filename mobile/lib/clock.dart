import 'dart:math';

import 'package:flutter/material.dart';

import 'neu.dart';

/// face: 0 analog, 1 LED, 2 dots, 3 big, 4 flip
class ClockPainter extends CustomPainter {
  ClockPainter(this.skin, this.face, this.total, this.left);
  final Skin skin;
  final int face, total, left;

  static const _segments = [
    0x3f,
    0x06,
    0x5b,
    0x4f,
    0x66,
    0x6d,
    0x7d,
    0x07,
    0x7f,
    0x6f,
  ];
  static const _rows = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [31, 2, 4, 2, 1, 17, 14],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14],
    [6, 8, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 2, 12],
  ];

  String _mmss(int s) =>
      '${(s ~/ 60).toString().padLeft(2, '0')}:${(s % 60).toString().padLeft(2, '0')}';

  void _text(Canvas c, String s, Offset at, double size, Color color) {
    final p = TextPainter(
      text: TextSpan(
        text: s,
        style: TextStyle(
          fontFamily: 'Geist',
          fontSize: size,
          fontWeight: FontWeight.w500,
          color: color,
        ),
      ),
      textDirection: TextDirection.ltr,
    )..layout();
    p.paint(c, at - Offset(p.width / 2, p.height / 2));
  }

  @override
  void paint(Canvas canvas, Size size) {
    final mid = size.center(Offset.zero);
    final paint = Paint()..strokeCap = StrokeCap.round;
    if (face == 0) {
      const r = 80.0;
      final part = total == 0 ? 0.0 : (total - left) / total;
      final ring = Rect.fromCircle(center: mid, radius: r);
      paint
        ..style = PaintingStyle.stroke
        ..strokeWidth = 4
        ..color = skin.well;
      canvas.drawArc(ring, 0, 2 * pi, false, paint);
      canvas.drawArc(
        ring,
        -pi / 2,
        2 * pi * part,
        false,
        paint..color = orange,
      );
      final a = 2 * pi * part - pi / 2;
      final dir = Offset(cos(a), sin(a));
      canvas.drawLine(
        mid,
        mid + dir * 62,
        paint
          ..color = skin.ink
          ..strokeWidth = 2,
      );
      canvas.drawCircle(mid + dir * r, 6, Paint()..color = orange);
      canvas.drawCircle(mid, 8, Paint()..color = skin.hi);
      _text(
        canvas,
        _mmss(total - left),
        mid + const Offset(0, 40),
        26,
        skin.ink,
      );
      return;
    }
    final s = _mmss(min(left, 5999));
    final off = skin.lo.withValues(alpha: .22);
    if (face >= 3) {
      for (var i = 0; i < 5; i++) {
        final c = mid + Offset((i - 2) * (face == 4 ? 80 : 68), 0);
        if (face == 4 && i != 2) {
          canvas.drawRRect(
            RRect.fromRectAndRadius(
              Rect.fromCenter(center: c, width: 72, height: 126),
              const Radius.circular(14),
            ),
            Paint()..color = skin.bg,
          );
        }
        _text(canvas, s[i], c, 104, skin.ink);
        if (face == 4 && i != 2)
          canvas.drawLine(
            c - const Offset(36, 0),
            c + const Offset(36, 0),
            paint
              ..color = skin.well
              ..strokeWidth = 2,
          );
      }
      return;
    }
    var x = mid.dx - 184;
    final top = mid.dy - 60;
    for (var i = 0; i < 5; i++) {
      if (i == 2) {
        for (final y in [35.0, 85.0]) {
          canvas.drawCircle(
            Offset(x + 14, top + y),
            8,
            Paint()..color = orange,
          );
        }
        x += 40;
        continue;
      }
      final d = int.parse(s[i]);
      if (face == 1) {
        const l = [
          [8, 0, 54, 0],
          [62, 6, 62, 54],
          [62, 66, 62, 114],
          [8, 120, 54, 120],
          [0, 66, 0, 114],
          [0, 6, 0, 54],
          [8, 60, 54, 60],
        ];
        for (var k = 0; k < 7; k++) {
          paint
            ..color = (_segments[d] >> k & 1) == 1 ? orange : off
            ..strokeWidth = 11;
          canvas.drawLine(
            Offset(x + l[k][0], top + l[k][1]),
            Offset(x + l[k][2], top + l[k][3]),
            paint,
          );
        }
      } else {
        for (var row = 0; row < 7; row++) {
          for (var col = 0; col < 5; col++) {
            final lit = (_rows[d][row] >> (4 - col) & 1) == 1;
            canvas.drawCircle(
              Offset(x + col * 15.5, top + row * 20),
              6.5,
              Paint()..color = lit ? orange : off,
            );
          }
        }
      }
      x += 82;
    }
  }

  @override
  bool shouldRepaint(ClockPainter o) =>
      o.left != left || o.total != total || o.face != face || o.skin != skin;
}
