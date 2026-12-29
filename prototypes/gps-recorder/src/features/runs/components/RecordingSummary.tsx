import { StyleSheet, Text, View } from 'react-native';
import { locale, t } from '../../../shared/i18n.ts';
import { colors, spacing } from '../../../shared/theme.ts';
import { recordingStore } from '../deviceStore.ts';
import { summaryRows } from '../format.ts';
import type { Recording } from '../recordingStore.ts';
import { summarizeTrack } from '../trackSummary.ts';

interface RecordingSummaryProps {
  recording: Recording;
  now: number;
}

export function RecordingSummary({ recording, now }: RecordingSummaryProps) {
  const summary = summarizeTrack(recordingStore.points(recording.id), recordingStore.steps(recording.id));
  const durationMs = (recording.stoppedAt ?? now) - recording.startedAt;

  return (
    <View>
      {summaryRows(summary, durationMs, locale).map(([name, value]) => (
        <View key={name} accessible style={styles.row}>
          <Text style={styles.name}>{t(`gpsRecorder.stats.${name}`)}</Text>
          <Text style={styles.value}>{value}</Text>
        </View>
      ))}
    </View>
  );
}

const styles = StyleSheet.create({
  row: { flexDirection: 'row', justifyContent: 'space-between', gap: spacing.medium, paddingVertical: 4 },
  name: { flexShrink: 1, color: colors.mutedText, fontSize: 16 },
  value: { color: colors.text, fontSize: 16, fontWeight: '600', fontVariant: ['tabular-nums'] },
});
