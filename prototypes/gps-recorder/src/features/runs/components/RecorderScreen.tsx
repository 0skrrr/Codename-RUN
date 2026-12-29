import { useState } from 'react';
import { Platform, ScrollView, StatusBar, StyleSheet, Text, View } from 'react-native';
import { Button } from '../../../shared/Button.tsx';
import { t } from '../../../shared/i18n.ts';
import { colors, spacing } from '../../../shared/theme.ts';
import type { Activity } from '../activities.ts';
import { useRecorder } from '../useRecorder.ts';
import { ActivityPicker } from './ActivityPicker.tsx';
import { FinishedRecording } from './FinishedRecording.tsx';
import { RecordingSummary } from './RecordingSummary.tsx';

const IOS_TOP_INSET = 60;
const topInset = Platform.OS === 'ios' ? IOS_TOP_INSET : (StatusBar.currentHeight ?? 0) + spacing.medium;

export function RecorderScreen() {
  const [activity, setActivity] = useState<Activity>('running');
  const { active, finished, problem, isBusy, now, start, stop, share, remove } = useRecorder();

  return (
    <ScrollView style={styles.screen} contentContainerStyle={styles.content}>
      <Text accessibilityRole="header" style={styles.title}>
        {t('gpsRecorder.title')}
      </Text>
      {problem && (
        <Text accessibilityRole="alert" style={styles.problem}>
          {t(`gpsRecorder.problem.${problem}`)}
        </Text>
      )}
      {active ? (
        <View style={styles.section}>
          <Text style={styles.heading}>
            {t('gpsRecorder.recording', { activity: t(`gpsRecorder.activity.${active.activity}`) })}
          </Text>
          <RecordingSummary recording={active} now={now} />
          <Button label={t('gpsRecorder.stop')} tone="danger" isDisabled={isBusy} onPress={stop} />
        </View>
      ) : (
        <View style={styles.section}>
          <Text style={styles.body}>{t('gpsRecorder.intro')}</Text>
          <ActivityPicker selected={activity} onSelect={setActivity} />
          <Button label={t('gpsRecorder.start')} tone="primary" isDisabled={isBusy} onPress={() => start(activity)} />
          <Text style={styles.body}>{t('gpsRecorder.privacy')}</Text>
        </View>
      )}
      <Text accessibilityRole="header" style={styles.heading}>
        {t('gpsRecorder.finished.title')}
      </Text>
      {finished.length === 0 && <Text style={styles.body}>{t('gpsRecorder.finished.empty')}</Text>}
      {finished.map((recording) => (
        <FinishedRecording key={recording.id} recording={recording} onShare={share} onDelete={remove} />
      ))}
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: colors.background },
  content: { gap: spacing.medium, padding: spacing.medium, paddingTop: topInset, paddingBottom: spacing.large * 2 },
  section: { gap: spacing.medium },
  title: { color: colors.text, fontSize: 26, fontWeight: '700' },
  heading: { color: colors.text, fontSize: 20, fontWeight: '600' },
  body: { color: colors.mutedText, fontSize: 16, lineHeight: 22 },
  problem: { color: colors.danger, fontSize: 16, fontWeight: '600' },
});
