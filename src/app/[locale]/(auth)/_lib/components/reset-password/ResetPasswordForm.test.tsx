import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { ResetPasswordForm } from '@/app/[locale]/(auth)/_lib/components/reset-password/ResetPasswordForm';
import { resetPasswordAction } from '@/app/[locale]/(auth)/_lib/services/auth.service';
import { renderWithProviders } from '@/testing/render';

vi.mock('@/app/[locale]/(auth)/_lib/services/auth.service', () => ({ resetPasswordAction: vi.fn() }));
vi.mock('next/navigation', () => ({ useRouter: () => ({ push: vi.fn() }) }));

describe('ResetPasswordForm validation', () => {
  it('SF-AUTH-01: shows an error on both empty password fields and sends nothing [TC-FORM-004]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<ResetPasswordForm token="token-1" uid="uid-1" />);

    await user.click(screen.getByRole('button', { name: 'Đặt lại mật khẩu' }));

    await waitFor(() => {
      expect(screen.getByLabelText('Mật khẩu mới')).toBeInvalid();
    });
    expect(screen.getByLabelText('Mật khẩu mới')).toHaveAccessibleDescription('Mật khẩu tối thiểu 8 ký tự');
    expect(screen.getByLabelText('Mật khẩu mới')).toBeInvalid();
    expect(screen.getByLabelText('Xác nhận mật khẩu mới')).toHaveAccessibleDescription('Vui lòng xác nhận mật khẩu');
    expect(screen.getByLabelText('Xác nhận mật khẩu mới')).toBeInvalid();
    expect(resetPasswordAction).not.toHaveBeenCalled();
  });

  it('SF-AUTH-01: rejects a confirmation that differs from the password [TC-FORM-008]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<ResetPasswordForm token="token-1" uid="uid-1" />);

    await user.type(screen.getByLabelText('Mật khẩu mới'), 'matkhau-dai-1');
    await user.type(screen.getByLabelText('Xác nhận mật khẩu mới'), 'matkhau-dai-2');
    await user.click(screen.getByRole('button', { name: 'Đặt lại mật khẩu' }));

    await waitFor(() => {
      expect(screen.getByLabelText('Xác nhận mật khẩu mới')).toHaveAccessibleDescription('Mật khẩu không khớp');
    });
    expect(screen.getByLabelText('Mật khẩu mới')).toBeValid();
    expect(resetPasswordAction).not.toHaveBeenCalled();
  });
});
