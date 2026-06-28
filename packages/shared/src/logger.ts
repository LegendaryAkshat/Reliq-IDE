import type { LogLevel } from '@reliq/types';

export type LoggerContext = Record<string, string | number | boolean | undefined>;

export interface Logger {
  debug(message: string, context?: LoggerContext): void;
  info(message: string, context?: LoggerContext): void;
  warn(message: string, context?: LoggerContext): void;
  error(message: string, context?: LoggerContext): void;
  trace(message: string, context?: LoggerContext): void;
  setLevel(level: LogLevel): void;
}

class ConsoleLogger implements Logger {
  private level: LogLevel = 'info';

  setLevel(level: LogLevel): void {
    this.level = level;
  }

  debug(message: string, context?: LoggerContext): void {
    this.write('debug', message, context);
  }

  info(message: string, context?: LoggerContext): void {
    this.write('info', message, context);
  }

  warn(message: string, context?: LoggerContext): void {
    this.write('warn', message, context);
  }

  error(message: string, context?: LoggerContext): void {
    this.write('error', message, context);
  }

  trace(message: string, context?: LoggerContext): void {
    this.write('trace', message, context);
  }

  private write(level: LogLevel, message: string, context?: LoggerContext): void {
    if (!this.shouldLog(level)) {
      return;
    }

    const payload: Record<string, unknown> = {
      timestamp: new Date().toISOString(),
      level,
      message,
      ...context,
    };

    switch (level) {
      case 'error':
        console.error(payload);
        break;
      case 'warn':
        console.warn(payload);
        break;
      case 'debug':
      case 'trace':
        console.debug(payload);
        break;
      default:
        console.info(payload);
    }
  }

  private shouldLog(level: LogLevel): boolean {
    const order: LogLevel[] = ['trace', 'debug', 'info', 'warn', 'error'];
    return order.indexOf(level) >= order.indexOf(this.level);
  }
}

export const logger: Logger = new ConsoleLogger();
