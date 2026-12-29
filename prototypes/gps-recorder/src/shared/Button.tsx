import { Pressable, StyleSheet, Text } from 'react-native';
import { colors, MIN_TOUCH_SIZE, spacing } from './theme.ts';

interface ButtonProps {
  label: string;
  accessibilityLabel?: string;
  tone: 'primary' | 'danger';
  isDisabled?: boolean;
  onPress: () => void;
}

export function Button({ label, accessibilityLabel = label, tone, isDisabled = false, onPress }: ButtonProps) {
  return (
    <Pressable
      accessibilityRole="button"
      accessibilityLabel={accessibilityLabel}
      accessibilityState={{ disabled: isDisabled }}
      disabled={isDisabled}
      onPress={onPress}
      style={({ pressed }) => [styles.button, { backgroundColor: colors[tone] }, (pressed || isDisabled) && styles.faded]}
    >
      <Text style={styles.label}>{label}</Text>
    </Pressable>
  );
}

const styles = StyleSheet.create({
  button: {
    minHeight: MIN_TOUCH_SIZE,
    paddingHorizontal: spacing.medium,
    paddingVertical: spacing.small,
    borderRadius: 8,
    alignItems: 'center',
    justifyContent: 'center',
  },
  faded: { opacity: 0.6 },
  label: { color: colors.onStrong, fontSize: 17, fontWeight: '600' },
});
