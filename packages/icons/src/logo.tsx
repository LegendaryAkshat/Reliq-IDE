import type { ImgHTMLAttributes } from 'react';

export interface ReliqLogoProps extends Omit<ImgHTMLAttributes<HTMLImageElement>, 'src' | 'alt'> {
  size?: number;
  alt?: string;
}

const LOGO_SRC = '/logo.png';

export function ReliqLogo({ size = 48, alt = 'Reliq', className, style, ...props }: ReliqLogoProps) {
  return (
    <img
      src={LOGO_SRC}
      alt={alt}
      width={size}
      height={size}
      className={className}
      style={{ width: size, height: size, objectFit: 'contain', ...style }}
      {...props}
    />
  );
}
