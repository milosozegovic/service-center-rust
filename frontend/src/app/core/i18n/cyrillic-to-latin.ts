// prettier-ignore
const LETTERS: Record<string, string> = {
  А: 'A', Б: 'B', В: 'V', Г: 'G', Д: 'D', Ђ: 'Đ', Е: 'E', Ж: 'Ž', З: 'Z', И: 'I',
  Ј: 'J', К: 'K', Л: 'L', Љ: 'Lj', М: 'M', Н: 'N', Њ: 'Nj', О: 'O', П: 'P', Р: 'R',
  С: 'S', Т: 'T', Ћ: 'Ć', У: 'U', Ф: 'F', Х: 'H', Ц: 'C', Ч: 'Č', Џ: 'Dž', Ш: 'Š',
  а: 'a', б: 'b', в: 'v', г: 'g', д: 'd', ђ: 'đ', е: 'e', ж: 'ž', з: 'z', и: 'i',
  ј: 'j', к: 'k', л: 'l', љ: 'lj', м: 'm', н: 'n', њ: 'nj', о: 'o', п: 'p', р: 'r',
  с: 's', т: 't', ћ: 'ć', у: 'u', ф: 'f', х: 'h', ц: 'c', ч: 'č', џ: 'dž', ш: 'š',
};

const isUpper = (char: string | undefined) => !!char && char !== char.toLowerCase();
const isLetter = (char: string | undefined) => !!char && char.toLowerCase() !== char.toUpperCase();

/**
 * Serbian Cyrillic to Latin. Љ, Њ and Џ become two letters, which are all caps inside an
 * all-caps word ("ЉУБАВ" → "LJUBAV") and capitalized otherwise ("Љубав" → "Ljubav").
 */
export function cyrillicToLatin(text: string): string {
  return text.replace(/[Ѐ-ӿ]/g, (char, offset: number) => {
    const latin = LETTERS[char] ?? char;
    const next = text[offset + 1];
    const allCaps = isUpper(next) || (!isLetter(next) && isUpper(text[offset - 1]));

    return latin.length === 2 && isUpper(char) && allCaps ? latin.toUpperCase() : latin;
  });
}
