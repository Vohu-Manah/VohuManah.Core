import { appMessage } from '@/app/messages/appMessages';
import type { ApiError } from '@/app/services/api/types';

const STATUS_MESSAGES: Record<number, string> = {
  400: 'درخواست نامعتبر است',
  401: 'احراز هویت شما ناموفق بود',
  403: 'شما مجاز به دسترسی به این بخش نیستید',
  404: 'مورد درخواستی یافت نشد',
  405: 'روش درخواست مجاز نیست',
  409: 'تعارض در داده‌ها رخ داد',
  415: 'نوع داده ارسال‌شده پشتیبانی نمی‌شود',
  422: 'داده‌های ارسال‌شده نامعتبر هستند',
  500: 'خطای سرور رخ داد',
  502: 'درگاه نامعتبر است',
  503: 'سرویس در دسترس نیست',
  504: 'مهلت پاسخ‌گویی سرویس به پایان رسید',
};

const AXIOS_GENERIC = /^Request failed with status code \d+$/;

function extractDescription(value: unknown): string {
  if (value === null || value === undefined) {
    return '';
  }
  if (typeof value === 'string') {
    return value;
  }
  if (typeof value === 'object') {
    if ('description' in value && typeof value.description === 'string') {
      return value.description;
    }
    return '';
  }
  return String(value);
}

export function getStatusMessage(status: number | undefined): string | null {
  return typeof status === 'number' && STATUS_MESSAGES[status] ? STATUS_MESSAGES[status] : null;
}

export function getErrorMessage(error: unknown, fallback = 'خطای نامشخص'): string {
  if (error && typeof error === 'object') {
    const raw = (error as { response?: { data?: unknown }; message?: unknown; detail?: unknown; title?: unknown; status?: unknown });

    const responseData = raw.response?.data;
    const problem = (typeof responseData === 'object' && responseData !== null ? responseData : {}) as {
      detail?: unknown;
      errorMessage?: unknown;
      title?: unknown;
      message?: unknown;
    };

    if (typeof problem.detail === 'string' && problem.detail.trim()) {
      return problem.detail;
    }
    if (typeof problem.errorMessage === 'string' && problem.errorMessage.trim()) {
      return problem.errorMessage;
    }

    if (typeof raw.detail === 'string' && raw.detail.trim()) {
      return raw.detail;
    }

    const message = typeof raw.message === 'string' ? raw.message.trim() : '';
    if (message && !AXIOS_GENERIC.test(message)) {
      return message;
    }

    const status = typeof raw.status === 'number' ? raw.status : undefined;
    const statusMessage = getStatusMessage(status);
    if (statusMessage) {
      return statusMessage;
    }

    if (typeof raw.title === 'string' && raw.title.trim()) {
      return raw.title;
    }
    const problemTitle = typeof problem.title === 'string' && problem.title.trim() ? problem.title : '';
    if (problemTitle) {
      return problemTitle;
    }
    if (message) {
      return message;
    }
  }
  return fallback;
}

export function getErrorParts(error: unknown, fallback = 'خطای نامشخص'): { title: string; detail: string } {
  if (error && typeof error === 'object') {
    const raw = (error as { response?: { data?: unknown }; message?: unknown; detail?: unknown; title?: unknown; status?: unknown });

    const responseData = raw.response?.data;
    const problem = (typeof responseData === 'object' && responseData !== null ? responseData : {}) as {
      detail?: unknown;
      errorMessage?: unknown;
      title?: unknown;
      message?: unknown;
      status?: unknown;
    };

    let detail = typeof problem.detail === 'string' ? problem.detail.trim() : '';
    if (detail) {
      const status = typeof problem.status === 'number' ? problem.status : typeof raw.status === 'number' ? raw.status : undefined;
      const statusMessage = getStatusMessage(status);
      const title = statusMessage ?? (typeof problem.title === 'string' ? problem.title : '');
      return { title: title || fallback, detail };
    }

    if (typeof problem.errorMessage === 'string' && problem.errorMessage.trim()) {
      detail = problem.errorMessage;
    } else if (typeof raw.detail === 'string' && raw.detail.trim()) {
      detail = raw.detail;
    } else if (typeof raw.title === 'string' && raw.title.trim()) {
      detail = raw.title;
    }

    if (detail) {
      const status = typeof raw.status === 'number' ? raw.status : undefined;
      const statusMessage = getStatusMessage(status);
      return { title: statusMessage ?? fallback, detail };
    }

    const message = typeof raw.message === 'string' ? raw.message.trim() : '';
    if (message && !AXIOS_GENERIC.test(message)) {
      const status = typeof raw.status === 'number' ? raw.status : undefined;
      const statusMessage = getStatusMessage(status);
      return { title: statusMessage ?? fallback, detail: message };
    }

    const status = typeof raw.status === 'number' ? raw.status : undefined;
    const statusMessage = getStatusMessage(status);
    if (statusMessage) {
      return { title: statusMessage, detail: '' };
    }
  }
  return { title: fallback, detail: '' };
}

export function handleApiError(error: unknown, defaultMessage = 'خطا در انجام عملیات') {
  const apiError = error as ApiError;

  if (
    apiError.status === 0 ||
    apiError.message === 'خطا در بستر ارتباطی و شبکه دسترسی به سرویس ها ناموفق'
  ) {
    appMessage.error('خطا در بستر ارتباطی و شبکه دسترسی به سرویس ها ناموفق');
    return;
  }

  if (apiError.errors && Object.keys(apiError.errors).length > 0) {
    const errorMessages: string[] = [];

    Object.entries(apiError.errors).forEach(([, messages]) => {
      if (Array.isArray(messages)) {
        messages.forEach((msg) => {
          const description = extractDescription(msg);
          if (description && description.trim()) {
            errorMessages.push(description);
          }
        });
      } else if (messages) {
        const description = extractDescription(messages);
        if (description && description.trim()) {
          errorMessages.push(description);
        }
      }
    });

    if (errorMessages.length > 0) {
      errorMessages.forEach((errorMsg, index) => {
        setTimeout(() => {
          const fullMessage =
            apiError.title && apiError.title.trim() ? `${apiError.title}\n${errorMsg}` : errorMsg;
          appMessage.error(defaultMessage, fullMessage);
        }, index * 100);
      });
      return;
    }
  }

  const specificMessage = apiError.detail?.trim() || apiError.message?.trim();

  if (
    specificMessage &&
    specificMessage !== 'یک یا چند خطای اعتبارسنجی رخ داده است' &&
    !AXIOS_GENERIC.test(specificMessage)
  ) {
    const fullMessage =
      apiError.title && apiError.title.trim()
        ? `${apiError.title}\n${specificMessage}`
        : specificMessage;
    appMessage.error(defaultMessage, fullMessage);
    return;
  }

  const statusMessage = getStatusMessage(apiError.status);
  if (statusMessage) {
    appMessage.error(defaultMessage, statusMessage);
    return;
  }

  appMessage.error(defaultMessage);
}
