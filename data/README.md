# data/words.tsv

Armenian word list with relative frequencies (`word<TAB>count`), top 150,000 words, embedded into `armtype-core`.

Built with `tools/wordfreq` from:
1. **Armenian Wikipedia** dump (`hywiki-latest-pages-articles.xml.bz2`, Dec 2026), text © Wikipedia contributors, CC BY-SA 4.0. Wiki-markup words (կատեգորիա, պատկեր, վերահղում, ծանոթագրություններ, հղումներ) divided by 100.
2. **FrequencyWords** `content/2018/hy/hy_full.txt` (OpenSubtitles 2018) by Hermit Dave, https://github.com/hermitdave/FrequencyWords, content CC BY-SA 4.0. Weight ×3 (conversational language).

This word list is therefore distributed under **CC BY-SA 4.0**.

Rebuild:
```
bzcat hywiki-latest-pages-articles.xml.bz2 | cargo run --release -p wordfreq -- count --min 3 > wiki.tsv
awk -F'\t' 'BEGIN{split("կատեգորիա պատկեր վերահղում ծանոթագրություններ հղումներ",m," ");for(i in m)s[m[i]]=1} {if($1 in s)$2=int($2/100); print $1"\t"$2}' wiki.tsv > wiki_clean.tsv
cargo run --release -p wordfreq -- merge --top 150000 wiki_clean.tsv:1 hy_full.txt:3 > data/words.tsv
```
