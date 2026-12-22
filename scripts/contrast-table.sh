#!/usr/bin/env bash
# QA-021 / TC-012: WCAG 2.x contrast ratios of every palette token on every surface, read straight
# from crates/pulse-core/src/theme.rs (the one palette both front ends use). Text needs 4.5, chart
# lines, the focus ring and other non-text marks need 3.0 (the unit tests in theme.rs hold the same bars).
# usage: contrast-table.sh [theme.rs]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
perl -e '
sub lin { my $c = shift() / 255; $c <= 0.03928 ? $c / 12.92 : (($c + 0.055) / 1.055) ** 2.4 }
sub lum { my $h = shift; 0.2126 * lin(($h >> 16) & 255) + 0.7152 * lin(($h >> 8) & 255) + 0.0722 * lin($h & 255) }
sub ratio { my ($a, $b) = (lum($_[0]), lum($_[1])); (($a > $b ? $a : $b) + 0.05) / (($a > $b ? $b : $a) + 0.05) }
local $/; open my $f, "<", $ARGV[0] or die; my $src = <$f>; my $bad = 0;
for my $name (qw(DARK LIGHT)) {
  $src =~ /pub const $name: Palette = Palette \{(.*?)\};/s or die "no $name"; my %t = $1 =~ /(\w+): rgb\(0x([0-9a-f]{6})\)/g;
  $t{$_} = hex $t{$_} for keys %t;
  print "$name (ratio on bg / card / card_hover)\n";
  for my $k (qw(text text_dim danger focus accent_cpu accent_mem accent_disk accent_net accent_temp accent_batt accent_gpu)) {
    my $need = $k =~ /^(text|text_dim|danger)$/ ? 4.5 : 3.0;
    my @r = map { ratio($t{$k}, $t{$_}) } qw(bg card card_hover);
    my $ok = (grep { $_ < $need } @r) ? "BELOW $need" : "ok (>= $need)"; $bad++ if $ok =~ /BELOW/;
    printf "  %-11s %5.2f %5.2f %5.2f  %s\n", $k, @r, $ok;
  }
}
print $bad ? "RESULT: $bad token(s) below the bar\n" : "RESULT: every token meets its bar on every surface\n"; exit($bad ? 1 : 0)
' "${1:-$here/../crates/pulse-core/src/theme.rs}"
