import { memo } from 'react';
import { Alert, StyleSheet, Text, View } from 'react-native';
import { Button } from '../../../shared/Button.tsx';
import { locale, t } from '../../../shared/i18n.ts';
import { colors, spacing } from '../../../shared/theme.ts';
import type { Recording } from '../recordingStore.ts';
import { RecordingSummary } from './RecordingSummary.tsx';

interface FinishedRecordingProps {
  recording: Recording;
  onShare: (recording: Recording) => void;
  onDelete: (recording: Recording) => void;
}

function confirmDelete(onConfirm: () => void): void {
  Alert.alert(t('gpsRecorder.delete.title'), t('gpsRecorder.delete.body'), [
    { text: t('gpsRecorder.cancel'), style: 'cancel' },
    { text: t('gpsRecorder.delete'), style: 'destructive', onPress: onConfirm },
  ]);
}

export const FinishedRecording = memo(function FinishedRecording({
  recording,
  onShare,
  onDelete,
}: FinishedRecordingProps) {
  const startedAt = new Date(recording.startedAt).toLocaleString(locale);
  const name = `${t(`gpsRecorder.activity.${recording.activity}`)}, ${startedAt}`;

  return (
    <View style={styles.card}>
      <Text accessibilityRole="header" style={styles.title}>
        {name}
      </Text>
      <RecordingSummary recording={recording} now={recording.startedAt} />
      <View style={styles.actions}>
        <Button
          label={t('gpsRecorder.share')}
          accessibilityLabel={t('gpsRecorder.shareLabel', { name })}
          tone="primary"
          onPress={() => onShare(recording)}
        />
        <Button
          label={t('gpsRecorder.delete')}
          accessibilityLabel={t('gpsRecorder.deleteLabel', { name })}
          tone="danger"
          onPress={() => confirmDelete(() => onDelete(recording))}
        />
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  card: { gap: spacing.small, padding: spacing.medium, borderRadius: 8, backgroundColor: colors.surface },
  title: { color: colors.text, fontSize: 17, fontWeight: '600' },
  actions: { flexDirection: 'row', flexWrap: 'wrap', gap: spacing.small },
});
