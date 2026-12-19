import React, { createContext, useContext, useEffect, useState } from 'react';
import type { Session } from '@supabase/supabase-js';
import { bindAuthRefresh, supabase } from './supabase';

const AuthContext = createContext<{ session: Session | null; loading: boolean }>(
  { session: null, loading: true }
);

export function AuthProvider({ children }: { children: React.ReactNode }) {
  const [session, setSession] = useState<Session | null>(null);
  const [loading, setLoading] = useState(true);
  useEffect(() => {
    const { data: { subscription } } = supabase.auth.onAuthStateChange((_event, next) => {
      setSession(next);
      setLoading(false);
    });
    const stop = bindAuthRefresh();
    return () => { subscription.unsubscribe(); stop(); };
  }, []);
  return <AuthContext.Provider value={{ session, loading }}>{children}</AuthContext.Provider>;
}

export const useAuth = () => useContext(AuthContext);
export const signIn = (email: string, password: string) =>
  supabase.auth.signInWithPassword({ email, password });
export const signUp = (email: string, password: string) =>
  supabase.auth.signUp({ email, password });
export const signOut = () => supabase.auth.signOut();
