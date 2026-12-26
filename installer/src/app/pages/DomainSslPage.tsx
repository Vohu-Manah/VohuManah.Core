import { useCallback, useEffect, useState } from 'react';
import {
  Alert,
  Badge,
  Box,
  Button,
  Card,
  Group,
  SimpleGrid,
  Stack,
  Text,
  TextInput,
  Title,
} from '@mantine/core';
import {
  IconAlertTriangle,
  IconCertificate,
  IconCheck,
  IconDownload,
  IconShieldCheck,
  IconWorldSearch,
  IconX,
} from '@tabler/icons-react';
import { save } from '@tauri-apps/plugin-dialog';
import { notifications } from '@mantine/notifications';
import type {
  DomainCheckReport,
  DomainGuides,
  ProgressEvent,
  TlsCertStatus,
} from '@/app/models/installer';
import { installerApi } from '@/app/services/installerApi';
import { LogConsole } from '@/app/components/LogConsole';

export function DomainSslPage({
  projectPath,
  defaultLanIp,
}: {
  projectPath: string;
  defaultLanIp: string;
}) {
  const [guides, setGuides] = useState<DomainGuides | null>(null);
  const [tlsStatus, setTlsStatus] = useState<TlsCertStatus | null>(null);
  const [domain, setDomain] = useState('');
  const [lanIp, setLanIp] = useState(defaultLanIp);
  const [checkResult, setCheckResult] = useState<DomainCheckReport | null>(null);
  const [busy, setBusy] = useState(false);
  const [logs, setLogs] = useState<ProgressEvent[]>([]);
  const [percent, setPercent] = useState(0);

  const loadInfo = useCallback(async () => {
    const [g, status] = await Promise.all([
      installerApi.getDomainGuides(),
      installerApi.getTlsStatus(projectPath),
    ]);
    setGuides(g);
    setTlsStatus(status);
  }, [projectPath]);

  useEffect(() => {
    loadInfo();
  }, [loadInfo]);

  useEffect(() => {
    setLanIp(defaultLanIp);
  }, [defaultLanIp]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    installerApi
      .onProgress((ev) => {
        if (ev.step.startsWith('tls')) {
          setPercent(ev.percent);
          setLogs((prev) => [...prev.slice(-100), ev]);
        }
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const handleCheckDomain = async () => {
    if (!domain.trim()) {
      notifications.show({ message: 'نام دامنه را وارد کنید.', color: 'orange' });
      return;
    }
    setBusy(true);
    try {
      const r = await installerApi.checkDomain(domain.trim());
      setCheckResult(r);
    } catch (err) {
      notifications.show({ title: 'خطا در بررسی دامنه', message: String(err), color: 'red' });
    } finally {
      setBusy(false);
    }
  };

  const applyTls = async (mode: 'domain' | 'ip' | 'custom' | 'http', value: string) => {
    setBusy(true);
    setLogs([]);
    setPercent(10);
    try {
      const msg = await installerApi.configureTls(projectPath, mode, value);
      notifications.show({ title: 'بروزرسانی HTTPS', message: msg, color: 'teal' });
      await loadInfo();
    } catch (err) {
      notifications.show({ title: 'خطا در تنظیم SSL', message: String(err), color: 'red' });
    } finally {
      setBusy(false);
    }
  };

  const handleExportCa = async () => {
    const dest = await save({
      defaultPath: 'vohumanah-local-ca.crt',
      filters: [{ name: 'Certificate', extensions: ['crt', 'pem'] }],
    });
    if (!dest) return;
    try {
      const msg = await installerApi.exportRootCa(projectPath, dest);
      notifications.show({ title: 'گواهی ذخیره شد', message: msg, color: 'teal' });
    } catch (err) {
      notifications.show({ title: 'خطا در خروجی گرفتن گواهی', message: String(err), color: 'red' });
    }
  };

  return (
    <Stack gap="lg">
      <div>
        <Title order={2}>دامنه، SSL / HTTPS و راهنمای VPS</Title>
        <Text c="dimmed" size="sm">
          پیکربندی Caddy به‌عنوان Reverse Proxy با گواهی Let's Encrypt، گواهی داخلی برای IP، یا
          گواهی صادرشده با acme.sh روی سرور لینوکس.
        </Text>
      </div>

      {guides && (
        <Alert color="orange" icon={<IconAlertTriangle size={20} />} title="هشدار صریح (الزامی)">
          <Text size="sm" fw={500}>
            {guides.warningFa}
          </Text>
        </Alert>
      )}

      {tlsStatus && (
        <Card withBorder padding="md">
          <Group justify="space-between" mb="sm">
            <Group gap="xs">
              <IconCertificate size={20} />
              <Title order={4}>وضعیت فعلی گواهی SSL</Title>
            </Group>
            <Badge color={tlsStatus.caddyRunning ? 'teal' : 'gray'} size="lg">
              {tlsStatus.configuredMode}
            </Badge>
          </Group>
          <SimpleGrid cols={{ base: 1, sm: 3 }}>
            <div>
              <Text size="xs" c="dimmed">
                تاریخ انقضا
              </Text>
              <Text className="ltr-text" fw={600}>
                {tlsStatus.notAfter || '-'}
              </Text>
            </div>
            <div>
              <Text size="xs" c="dimmed">
                روزهای باقی‌مانده
              </Text>
              <Badge color={tlsStatus.renewalWarning ? 'red' : 'teal'} variant="light">
                {tlsStatus.daysRemaining != null ? `${tlsStatus.daysRemaining} روز` : 'نامشخص'}
              </Badge>
            </div>
            <div>
              <Text size="xs" c="dimmed">
                مجوز کلید خصوصی
              </Text>
              <Badge color={tlsStatus.keyPermissionsOk ? 'teal' : 'red'} variant="light">
                {tlsStatus.keyPermissionsOk ? 'محدود (امن)' : 'نیاز به بررسی 0600'}
              </Badge>
            </div>
          </SimpleGrid>
          {tlsStatus.renewalWarning && (
            <Alert color="red" mt="sm">
              کمتر از ۳۰ روز به انقضای گواهی باقی مانده است؛ نسبت به تمدید اقدام کنید.
            </Alert>
          )}
        </Card>
      )}

      <SimpleGrid cols={{ base: 1, lg: 2 }}>
        <Card withBorder padding="md">
          <Stack gap="sm">
            <Title order={4}>حالت دامنه (توصیه‌شده — Let's Encrypt)</Title>
            <TextInput
              label="نام دامنه"
              placeholder="library.example.com"
              className="ltr-input"
              value={domain}
              onChange={(e) => setDomain(e.currentTarget.value)}
            />
            <Group>
              <Button
                variant="light"
                loading={busy}
                leftSection={<IconWorldSearch size={16} />}
                onClick={handleCheckDomain}
              >
                بررسی DNS و پورت‌ها
              </Button>
              <Button
                loading={busy}
                leftSection={<IconShieldCheck size={16} />}
                onClick={() => applyTls('domain', domain)}
              >
                فعال‌سازی HTTPS با Caddy
              </Button>
              <Button
                variant="outline"
                loading={busy}
                onClick={() => applyTls('custom', domain)}
              >
                استفاده از گواهی acme.sh
              </Button>
            </Group>

            {checkResult && (
              <Card withBorder padding="sm" bg="var(--mantine-color-default-hover)">
                <Stack gap={6}>
                  <CheckRow
                    label={`رکورد A / DNS (${checkResult.resolvedIps.join(', ') || 'یافت نشد'})`}
                    ok={checkResult.dnsOk}
                  />
                  <CheckRow label="باز بودن پورت محلی 80" ok={checkResult.port80OpenLocal} />
                  <CheckRow label="باز بودن پورت محلی 443" ok={checkResult.port443OpenLocal} />
                  <CheckRow
                    label={`پاسخ HTTPS (کد: ${checkResult.httpsStatusCode ?? '-'})`}
                    ok={checkResult.httpsReachable}
                  />
                </Stack>
              </Card>
            )}
          </Stack>
        </Card>

        <Card withBorder padding="md">
          <Stack gap="sm">
            <Title order={4}>حالت IP داخل شبکه (Self-Signed Caddy)</Title>
            <TextInput
              label="آدرس IP شبکه"
              className="ltr-input"
              value={lanIp}
              onChange={(e) => setLanIp(e.currentTarget.value)}
            />
            <Group>
              <Button
                loading={busy}
                leftSection={<IconCertificate size={16} />}
                onClick={() => applyTls('ip', lanIp)}
              >
                صدور گواهی داخلی HTTPS
              </Button>
              <Button
                variant="light"
                leftSection={<IconDownload size={16} />}
                onClick={handleExportCa}
              >
                ذخیره گواهی ریشه (.crt)
              </Button>
              <Button
                variant="subtle"
                color="gray"
                loading={busy}
                onClick={() => applyTls('http', '')}
              >
                بازگشت به HTTP شبکه
              </Button>
            </Group>
            <Text size="xs" c="dimmed">
              گواهی تولیدشده شامل تمام آدرس‌های IP محلی، 127.0.0.1 و localhost است. برای حذف هشدار
              مرورگر، فایل ذخیره‌شده (.crt) را در Windows به Trusted Root Certification Authorities،
              در <b>Firefox</b> (که مخزن گواهی مستقل دارد) به Settings → Privacy &amp; Security →
              Certificates → View Certificates → Authorities → Import (یا فعال‌سازی{' '}
              <span className="ltr-text">security.enterprise_roots.enabled</span>)، در macOS به
              Keychain Access (Always Trust)، و در Linux به /usr/local/share/ca-certificates اضافه
              کرده و update-ca-certificates را اجرا کنید.
            </Text>
          </Stack>
        </Card>
      </SimpleGrid>

      <LogConsole logs={logs} percent={percent} active={busy} />

      {guides && (
        <Card withBorder padding="md">
          <Stack gap="sm">
            <Title order={4}>راهنمای گام‌به‌گام انتشار روی دامنه (متن مرجع)</Title>
            <Text size="xs" c="dimmed">
              در سرورهای لینوکس بدون رابط گرافیکی (Headless VPS)، می‌توانید باینری{' '}
              <b className="ltr-text">vohumanah-installer-tui</b> را اجرا کرده و گواهی Let's Encrypt
              را به‌صورت خودکار با <b className="ltr-text">acme.sh</b> صادر نمایید.
            </Text>
            <Box component="pre" className="guide-pre">
              {guides.guideEn}
            </Box>
          </Stack>
        </Card>
      )}
    </Stack>
  );
}

function CheckRow({ label, ok }: { label: string; ok: boolean }) {
  return (
    <Group gap="xs">
      {ok ? <IconCheck size={16} color="teal" /> : <IconX size={16} color="red" />}
      <Text size="sm">{label}</Text>
    </Group>
  );
}
