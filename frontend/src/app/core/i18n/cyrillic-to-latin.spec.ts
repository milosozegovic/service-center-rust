import { describe, expect, it } from 'vitest';
import { cyrillicToLatin } from './cyrillic-to-latin';

describe('cyrillicToLatin', () => {
  it('converts letter by letter', () => {
    expect(cyrillicToLatin('Ђорђе Петровић, Бања Лука')).toBe('Đorđe Petrović, Banja Luka');
    expect(cyrillicToLatin('Чека дијелове')).toBe('Čeka dijelove');
  });

  it('writes Љ, Њ and Џ as two letters, capitalized or all caps like the word', () => {
    expect(cyrillicToLatin('Љубав Њива Џак')).toBe('Ljubav Njiva Džak');
    expect(cyrillicToLatin('ЉУБАВ ЊИВА ЏАК')).toBe('LJUBAV NJIVA DŽAK');
    expect(cyrillicToLatin('КРАЉ')).toBe('KRALJ');
  });

  it('leaves Latin, digits and placeholders alone', () => {
    expect(cyrillicToLatin('Makita GA9020')).toBe('Makita GA9020');
    expect(cyrillicToLatin('Радни налог {{ number }} је отворен.')).toBe(
      'Radni nalog {{ number }} je otvoren.',
    );
  });
});
