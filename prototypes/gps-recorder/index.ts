import { registerRootComponent } from 'expo';
import { registerLocationTask } from './src/features/runs/locationTask.ts';
import { RecorderScreen } from './src/features/runs/components/RecorderScreen.tsx';

registerLocationTask();
registerRootComponent(RecorderScreen);
