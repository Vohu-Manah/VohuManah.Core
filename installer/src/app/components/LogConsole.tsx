import { useEffect, useRef } from 'react';
import { Box, Progress, Text, Stack } from '@mantine/core';
import type { ProgressEvent } from '@/app/models/installer';

interface LogConsoleProps {
  logs: ProgressEvent[];
  percent?: number;
  active?: boolean;
}

export function LogConsole({ logs, percent, active }: LogConsoleProps) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (ref.current) {
      ref.current.scrollTop = ref.current.scrollHeight;
    }
  }, [logs.length]);

  if (logs.length === 0 && !active) return null;

  return (
    <Stack gap="xs">
      {typeof percent === 'number' && (
        <Progress
          value={percent}
          animated={active && percent < 100}
          color={percent >= 100 ? 'teal' : 'blue'}
          size="md"
          radius="xl"
        />
      )}
      <Box ref={ref} className="log-console">
        {logs.length === 0 ? (
          <Text size="xs" c="gray.5">
            در انتظار خروجی...
          </Text>
        ) : (
          logs.map((entry, idx) => (
            <div
              key={`${idx}-${entry.step}`}
              style={{
                color:
                  entry.level === 'warning'
                    ? '#f0b429'
                    : entry.level === 'error'
                      ? '#ff7b72'
                      : entry.level === 'debug'
                        ? '#8b949e'
                        : '#e6edf3',
              }}
            >
              [{entry.percent}%] {entry.message}
            </div>
          ))
        )}
      </Box>
    </Stack>
  );
}
