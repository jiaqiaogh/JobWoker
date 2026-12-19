import 'react-native-url-polyfill/auto';
import AsyncStorage from '@react-native-async-storage/async-storage';
import { createClient, processLock } from '@supabase/supabase-js';
import { AppState, Platform } from 'react-native';

export const supabase = createClient(
  'https://ujtyyqeogzrqqglddozs.supabase.co',
  'sb_publishable_jjuPvKRDm4_KLVgyAkI80g_PcqeGjkY',
  { auth: {
    ...(Platform.OS !== 'web' ? { storage: AsyncStorage } : {}),
    autoRefreshToken: true,
    persistSession: true,
    detectSessionInUrl: false,
    lock: processLock,
  } }
);

export function bindAuthRefresh() {
  if (Platform.OS === 'web') return () => {};
  const update = (state: string) => {
    if (state === 'active') supabase.auth.startAutoRefresh();
    else supabase.auth.stopAutoRefresh();
  };
  update(AppState.currentState);
  const subscription = AppState.addEventListener('change', update);
  return () => { subscription.remove(); supabase.auth.stopAutoRefresh(); };
}
