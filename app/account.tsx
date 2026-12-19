import React, { useState } from 'react';
import { ActivityIndicator, Alert, Button, StyleSheet, Text, TextInput, View } from 'react-native';
import { signIn, signOut, signUp, useAuth } from '@/lib/auth';

export default function AccountScreen() {
  const { session, loading } = useAuth();
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [busy, setBusy] = useState(false);
  const submit = async (register: boolean) => {
    if (!email.trim() || !password) {
      Alert.alert('请输入邮箱和密码');
      return;
    }
    setBusy(true);
    try {
      const { data, error } = await (register ? signUp : signIn)(email.trim(), password);
      if (error) throw error;
      setPassword('');
      if (register && !data.session) Alert.alert('请验证邮箱', '完成邮件验证后返回 APP 登录。');
    } catch (error) {
      Alert.alert('操作失败', error instanceof Error ? error.message : String(error));
    } finally { setBusy(false); }
  };
  const logout = async () => {
    setBusy(true);
    try {
      const { error } = await signOut();
      if (error) throw error;
    } catch (error) {
      Alert.alert('退出失败', error instanceof Error ? error.message : String(error));
    } finally { setBusy(false); }
  };
  if (loading) return <ActivityIndicator style={styles.container} />;
  return <View style={styles.container}>
    {session ? <>
      <Text style={styles.title}>我的账户</Text>
      <Text>{session.user.email}</Text>
      <Button title="退出登录" disabled={busy} onPress={logout} />
    </> : <>
      <Text style={styles.title}>YourWork 账户</Text>
      <TextInput style={styles.input} placeholder="邮箱" value={email} onChangeText={setEmail}
        keyboardType="email-address" autoCapitalize="none" autoCorrect={false} />
      <TextInput style={styles.input} placeholder="密码" value={password} onChangeText={setPassword}
        secureTextEntry autoCapitalize="none" />
      <Button title="登录" disabled={busy} onPress={() => submit(false)} />
      <Button title="注册" disabled={busy} onPress={() => submit(true)} />
    </>}
  </View>;
}
const styles = StyleSheet.create({
  container: { flex: 1, padding: 24, gap: 16, backgroundColor: '#fff' },
  title: { fontSize: 24, fontWeight: 'bold' },
  input: { borderWidth: 1, borderColor: '#ccc', borderRadius: 8, padding: 12 },
});
