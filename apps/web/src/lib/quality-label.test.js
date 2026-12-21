import { describe, expect, it } from 'vitest';
import { qualityLabel } from './quality-label.js';
describe('quality labels', () => {
    it('uses the Spanish insufficient-data message', () => {
        expect(qualityLabel.INSUFFICIENT).toBe('Sin datos suficientes');
    });
});
//# sourceMappingURL=quality-label.test.js.map