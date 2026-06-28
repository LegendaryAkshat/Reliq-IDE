import { describe, expect, it } from 'vitest';

import { APPLICATION_NAME } from '@reliq/shared';

describe('application constants', () => {
  it('defines the application name', () => {
    expect(APPLICATION_NAME).toBe('RELIQ');
  });
});
