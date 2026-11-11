import { mockFetch } from '../../test/mock-fetch';
import { apiClient } from './client';

describe('apiClient', () => {
  it('requests the generated path without doubling the prefix', async () => {
    mockFetch({ 'GET /api/v1/setup': { status: 200, body: { needed: true } } });

    const result = await apiClient.GET('/api/v1/setup');

    expect(result.data).toEqual({ needed: true });
  });
});
