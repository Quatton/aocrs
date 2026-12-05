use std::str::FromStr;

struct Parser {
    line: String,
    destroyed: Vec<usize>,
}

impl FromStr for Parser {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (line, destroyed_u) = s.split_once(' ').ok_or(())?;

        let line = line.to_string();
        let destroyed = destroyed_u
            .split(',')
            .flat_map(|x| x.parse::<usize>())
            .collect();

        Ok(Self { destroyed, line })
    }
}

impl Parser {
    fn count(&self) -> usize {
        let chunks: Vec<&str> = self.line.split('.').filter(|c| !c.is_empty()).collect();
        split_counter(&chunks, &self.destroyed)
    }
}

fn split_counter(chunks: &[&str], counts: &[usize]) -> usize {
    match chunks.split_first() {
        Some((&h, t)) => {
            // (1..counts.len())
            // .map(|n| counts.split_at(n))
            // .map(|(ch, ct)| count_str_chunk(h, ch) * split_counter(t, ct))
            // .sum()
            let mut sum = 0;
            for n in 1..=counts.len() {
                let (ch, ct) = counts.split_at(n);
                sum += count_str_chunk(h, ch) * split_counter(t, ct);
            }
            sum
        }
        None => {
            if counts.is_empty() {
                1
            } else {
                0
            }
        }
    }
}

fn count_str_chunk(s: &str, counts: &[usize]) -> usize {
    let res = match s.find('?') {
        None => {
            if counts.len() == 1 && s.len() == counts[0] || counts.is_empty() && s.is_empty() {
                1
            } else {
                0
            }
        }
        Some(idx) => {
            // count if .
            let (h, t) = s.split_at(idx);
            let t = &t[1..];
            let next_chunks = [h, t]
                .into_iter()
                .filter(|&c| !c.is_empty())
                .collect::<Vec<&str>>();
            let split_counter_res = split_counter(&next_chunks, counts);
            println!(
                "split_counter({:?}, {:?}) = {}",
                next_chunks, counts, split_counter_res
            );
            split_counter_res +

            // count if #
            {
                let mut s = s.to_owned();
                s.replace_range(idx..idx + 1, "#");
                count_str_chunk(&s, counts)
            }
        }
    };
    println!("count_str_chunk({:?}, {:?}) = {res}", s, counts);
    res
}

fn main() {
    let input = aoc::read_input_arg(2023, 12).expect("could not read input");

    let lines: Vec<Parser> = input.lines().flat_map(Parser::from_str).collect();

    let count: Vec<usize> = lines.iter().map(|l| l.count()).collect();

    println!("{count:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_str_chunk_empty() {
        let s = "";
        let counts = [];
        assert_eq!(count_str_chunk(s, &counts), 1);
    }

    #[test]
    fn count_str_chunk_one_sharp() {
        let s = "#";
        let counts = [1];
        assert_eq!(count_str_chunk(s, &counts), 1);
    }

    #[test]
    fn split_counter_empty() {
        let chunks = [];
        let counts = [];
        assert_eq!(split_counter(&chunks, &counts), 1);
    }

    #[test]
    fn split_counter_base_case() {
        let chunks = ["#"];
        let counts = [1];
        assert_eq!(split_counter(&chunks, &counts), 1);
    }

    #[test]
    fn test_count_3_sharps() {
        let s = "###";
        let counts = [3];
        assert_eq!(count_str_chunk(s, &counts), 1);
    }

    #[test]
    fn test_count_one_question_mark() {
        let s = "##?#";
        let counts = [4];
        assert_eq!(count_str_chunk(s, &counts), 1);
    }

    #[test]
    fn test_count_4_sharps() {
        let s = "####";
        let counts = [2, 1];
        assert_eq!(count_str_chunk(s, &counts), 0);
    }

    #[test]
    fn test_count_one_question_mark_with_split() {
        let h = "##";
        let ch = [2];
        let t = ["#"];
        let ct = [1];
        assert_eq!(count_str_chunk(h, &ch), 1);
        assert_eq!(split_counter(&t, &ct), 1);

        let s = "##?#";
        let counts = [2, 1];
        assert_eq!(count_str_chunk(s, &counts), 1);
    }

    #[test]
    fn test_sample_1() {
        let s = ["???", "###"];
        let counts = [1, 1, 3];
        assert_eq!(split_counter(&s, &counts), 1);
    }

    #[test]
    fn test_two_question_marks() {
        let s = ["??"];
        let counts = [1];
        assert_eq!(split_counter(&s, &counts), 2);
    }

    #[test]
    fn test_sample_2() {
        let s = ["??", "??", "?##"];
        let counts = [1, 1, 3];
        assert_eq!(split_counter(&s, &counts), 4);
    }

    #[test]
    fn test_sqq() {
        let s = ["#??"];
        let counts = [1];
        assert_eq!(split_counter(&s, &counts), 1);
    }

    #[test]
    fn test_four_question_marks() {
        let s = ["????"];
        let counts = [1];
        assert_eq!(split_counter(&s, &counts), 4);
    }

    #[test]
    fn test_sample_3() {
        let s = ["????", "######", "#####"];
        let counts = [1, 6, 5];
        assert_eq!(split_counter(&s, &counts), 4);
    }
}
