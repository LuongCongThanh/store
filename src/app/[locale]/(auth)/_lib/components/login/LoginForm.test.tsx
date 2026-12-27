import { screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { LoginForm } from '@/app/[locale]/(auth)/_lib/components/login/LoginForm';
import { loginAction } from '@/app/[locale]/(auth)/_lib/services/auth.service';
import { renderWithProviders } from '@/testing/render';

vi.mock('@/app/[locale]/(auth)/_lib/services/auth.service', () => ({ loginAction: vi.fn() }));
vi.mock('next/navigation', () => ({ useRouter: () => ({ push: vi.fn() }), useSearchParams: () => new URLSearchParams() }));

describe('LoginForm validation', () => {
  it('SF-AUTH-01: shows an error on empty email and password and sends nothing [TC-FORM-003]', async () => {
    const user = userEvent.setup();
    renderWithProviders(<LoginForm />);

    await user.click(screen.getByRole('button', { name: 'Đăng nhập' }));

    expect(await screen.findByText('Email không hợp lệ')).toBeVisible();
    expect(screen.getByText('Vui lòng nhập mật khẩu')).toBeVisible();
    expect(loginAction).not.toHaveBeenCalled();
  });
});
