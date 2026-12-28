import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { RegisterForm } from '@/app/[locale]/(auth)/_lib/components/register/RegisterForm';
import { registerAction } from '@/app/[locale]/(auth)/_lib/services/auth.service';
import { renderWithProviders } from '@/testing/render';

vi.mock('@/app/[locale]/(auth)/_lib/services/auth.service', () => ({ registerAction: vi.fn() }));
vi.mock('next/navigation', () => ({ useRouter: () => ({ push: vi.fn() }) }));

describe('RegisterForm validation', () => {
  it('SF-AUTH-01: shows an error on every empty field and sends nothing [TC-FORM-001]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<RegisterForm />);

    await user.click(screen.getByRole('button', { name: 'Tạo tài khoản' }));

    await waitFor(() => {
      expect(screen.getByLabelText('Họ')).toBeInvalid();
    });
    expect(screen.getByLabelText('Họ')).toHaveAccessibleDescription('Vui lòng nhập họ');
    expect(screen.getByLabelText('Họ')).toBeInvalid();
    expect(screen.getByLabelText('Tên')).toHaveAccessibleDescription('Vui lòng nhập tên');
    expect(screen.getByLabelText('Tên')).toBeInvalid();
    expect(screen.getByLabelText('Email')).toHaveAccessibleDescription('Email không hợp lệ');
    expect(screen.getByLabelText('Email')).toBeInvalid();
    expect(screen.getByLabelText('Mật khẩu')).toHaveAccessibleDescription('Mật khẩu tối thiểu 8 ký tự');
    expect(screen.getByLabelText('Mật khẩu')).toBeInvalid();
    expect(screen.getByLabelText('Xác nhận mật khẩu')).toHaveAccessibleDescription('Vui lòng xác nhận mật khẩu');
    expect(screen.getByLabelText('Xác nhận mật khẩu')).toBeInvalid();
    expect(registerAction).not.toHaveBeenCalled();
  });
});
