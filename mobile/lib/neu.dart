import 'package:flutter/material.dart';

const orange = Color(0xFFFF5C32);
const peach = Color(0xFFFF9268);

class Skin {
  const Skin(this.bg, this.hi, this.lo, this.ink, this.dim, this.well);
  final Color bg, hi, lo, ink, dim, well;
  static const light = Skin(
    Color(0xFFDFE4E1),
    Color(0xFFFFFFFF),
    Color(0xFFA0AEA8),
    Color(0xFF1D2321),
    Color(0xFF6C7873),
    Color(0xFFCED6D2),
  );
  static const dark = Skin(
    Color(0xFF262B2A),
    Color(0xFF3C4341),
    Color(0xFF0E1110),
    Color(0xFFE8EDEB),
    Color(0xFF8B9692),
    Color(0xFF212625),
  );
}

/// Raised, pressed or orange "liquid" surface with soft rounded borders.
class Neu extends StatelessWidget {
  const Neu(
    this.skin, {
    super.key,
    this.radius = 40,
    this.pressed = false,
    this.filled = false,
    this.onTap,
    this.child,
  });
  final Skin skin;
  final double radius;
  final bool pressed, filled;
  final VoidCallback? onTap;
  final Widget? child;

  @override
  Widget build(BuildContext context) {
    final round = BorderRadius.circular(radius);
    Widget box = DecoratedBox(
      decoration: BoxDecoration(
        borderRadius: round,
        color: pressed ? skin.well : skin.bg,
        gradient: filled ? const LinearGradient(colors: [peach, orange]) : null,
        boxShadow: pressed
            ? null
            : [
                BoxShadow(
                  color: (filled ? orange : skin.lo).withValues(alpha: .55),
                  offset: const Offset(8, 10),
                  blurRadius: 22,
                ),
                if (!filled)
                  BoxShadow(
                    color: skin.hi.withValues(alpha: .9),
                    offset: const Offset(-8, -8),
                    blurRadius: 20,
                  ),
              ],
      ),
      child: Center(child: child),
    );
    if (pressed)
      box = CustomPaint(foregroundPainter: _Inner(skin, radius), child: box);
    return onTap == null
        ? box
        : GestureDetector(
            behavior: HitTestBehavior.opaque,
            onTap: onTap,
            child: box,
          );
  }
}

class _Inner extends CustomPainter {
  _Inner(this.skin, this.radius);
  final Skin skin;
  final double radius;

  @override
  void paint(Canvas canvas, Size size) {
    final rr = RRect.fromRectAndRadius(
      Offset.zero & size,
      Radius.circular(radius),
    );
    canvas.clipRRect(rr);
    void edge(Color c, Offset o) {
      final path = Path()
        ..fillType = PathFillType.evenOdd
        ..addRect((Offset.zero & size).inflate(40))
        ..addRRect(rr.shift(o));
      canvas.drawPath(
        path,
        Paint()
          ..color = c
          ..maskFilter = const MaskFilter.blur(BlurStyle.normal, 8),
      );
    }

    edge(skin.lo.withValues(alpha: .8), const Offset(8, 9));
    edge(skin.hi.withValues(alpha: .7), const Offset(-7, -7));
  }

  @override
  bool shouldRepaint(_Inner old) => old.skin != skin;
}
