export const APPLICATION_NAME = 'Reliq';
export const APPLICATION_TAGLINE = 'Engineering the Future of Legacy Systems';
export const APPLICATION_VERSION = '0.1.0';

export const ROUTES = {
  splash: '/',
  login: '/login',
  workspace: '/workspace',
  ide: '/ide',
  settings: '/settings',
  about: '/about',
} as const;

export const SUPPORTED_LANGUAGES = [
  'COBOL',
  'JCL',
  'CICS',
  'VSAM',
  'DB2',
  'IMS',
  'PL/I',
] as const;
