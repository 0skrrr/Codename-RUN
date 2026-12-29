import { Pressable, StyleSheet, Text, View } from 'react-native';
import { t } from '../../../shared/i18n.ts';
import { colors, MIN_TOUCH_SIZE, spacing } from '../../../shared/theme.ts';
import { ACTIVITIES } from '../activities.ts';
import type { Activity } from '../activities.ts';

interface ActivityPickerProps {
  selected: Activity;
  onSelect: (activity: Activity) => void;
}

export function ActivityPicker({ selected, onSelect }: ActivityPickerProps) {
  return (
    <View accessibilityRole="radiogroup" accessibilityLabel={t('gpsRecorder.activity.label')} style={styles.options}>
      {ACTIVITIES.map((activity) => {
        const isSelected = activity === selected;
        return (
          <Pressable
            key={activity}
            accessibilityRole="radio"
            accessibilityState={{ checked: isSelected }}
            onPress={() => onSelect(activity)}
            style={[styles.option, isSelected && styles.selected]}
          >
            <View style={[styles.dot, isSelected && styles.selectedDot]} />
            <Text style={styles.label}>{t(`gpsRecorder.activity.${activity}`)}</Text>
          </Pressable>
        );
      })}
    </View>
  );
}

const styles = StyleSheet.create({
  options: { flexDirection: 'row', flexWrap: 'wrap', gap: spacing.small },
  option: {
    minHeight: MIN_TOUCH_SIZE,
    flexDirection: 'row',
    alignItems: 'center',
    gap: spacing.small,
    paddingHorizontal: spacing.medium,
    borderRadius: 8,
    borderWidth: 2,
    borderColor: colors.border,
    backgroundColor: colors.surface,
  },
  selected: { borderColor: colors.primary },
  dot: { width: 14, height: 14, borderRadius: 7, borderWidth: 2, borderColor: colors.border },
  selectedDot: { borderColor: colors.primary, backgroundColor: colors.primary },
  label: { color: colors.text, fontSize: 16 },
});
