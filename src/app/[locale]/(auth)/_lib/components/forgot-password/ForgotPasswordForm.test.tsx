import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { ForgotPasswordForm } from '@/app/[locale]/(auth)/_lib/components/forgot-password/ForgotPasswordForm';
import { forgotPasswordAction } from '@/app/[locale]/(auth)/_lib/services/auth.service';
import { renderWithProviders } from '@/testing/render';

vi.mock('@/app/[locale]/(auth)/_lib/services/auth.service', () => ({ forgotPasswordAction: vi.fn() }));

describe('ForgotPasswordForm validation', () => {
  it('SF-AUTH-03: shows an error on an empty email and sends nothing [TC-FORM-002]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<ForgotPasswordForm />);

    await user.click(screen.getByRole('button', { name: 'Gửi link đặt lại mật khẩu' }));

    await waitFor(() => {
      expect(screen.getByLabelText('Email')).toBeInvalid();
    });
    expect(screen.getByLabelText('Email')).toHaveAccessibleDescription('Email không hợp lệ');
    expect(screen.getByLabelText('Email')).toBeInvalid();
    expect(forgotPasswordAction).not.toHaveBeenCalled();
  });
});
