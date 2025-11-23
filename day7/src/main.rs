use std::collections::BTreeMap;
#[derive(Debug, Default)]
struct Directory {
    content: BTreeMap<String, DirectoryItem>,
}

#[derive(Debug)]
enum DirectoryItem {
    File(usize),
    Dir(Directory),
}

fn find<'a>(root: &'a mut Directory, path: &Vec<String>) -> &'a mut Directory {
    let mut current_dir = root;
    for p in path {
        match current_dir.content.get_mut(p).unwrap() {
            DirectoryItem::File(_) => panic!(),
            DirectoryItem::Dir(d) => current_dir = d,
        }
    }
    current_dir
}

fn parse_input(input: &str) -> Directory {
    let mut root: Directory = Default::default();
    let mut current_path: Vec<String> = Vec::new();
    let mut current_directory = &mut root;

    for l in input.lines() {
        if l == "$ cd /" {
            current_path.clear();
            current_directory = &mut root;
            continue;
        }
        if l == "$ cd .." {
            current_path.pop();
            current_directory = find(&mut root, &current_path);
            continue;
        } else if let Some(d) = l.strip_prefix("$ cd ") {
            let n = String::from(d);
            current_path.push(n.clone());

            match current_directory.content.get_mut(&n).unwrap() {
                DirectoryItem::File(_) => panic!(),
                DirectoryItem::Dir(d) => current_directory = d,
            }

            continue;
        } else if !l.starts_with("$ ") {
            if let Some(d) = l.strip_prefix("dir ") {
                let n = String::from(d);
                current_directory
                    .content
                    .entry(n)
                    .or_insert_with(|| DirectoryItem::Dir(Default::default()));
            } else {
                let mut split = l.split(' ');
                let s = split.next().unwrap().parse::<usize>().unwrap();
                let n = split.next().unwrap();
                if !current_directory.content.contains_key(n) {
                    current_directory
                        .content
                        .insert(String::from(n), DirectoryItem::File(s));
                }
            }
        }
    }

    root
}

fn compute_size_helper(dir: &Directory, sizes: &mut Vec<usize>) -> usize {
    let size = dir
        .content
        .values()
        .map(|i| match i {
            DirectoryItem::File(s) => *s,
            DirectoryItem::Dir(d) => compute_size_helper(d, sizes),
        })
        .sum();
    sizes.push(size);
    size
}

fn part1(root: &Directory) -> usize {
    let mut sizes = Vec::new();
    compute_size_helper(root, &mut sizes);
    sizes.iter().filter(|s| **s <= 100000).sum()
}

fn part2(root: &Directory) -> usize {
    let mut sizes = Vec::new();
    compute_size_helper(root, &mut sizes);
    let needed = 30000000 - (70000000 - sizes.last().unwrap());
    *sizes.iter().filter(|s| **s >= needed).min().unwrap()
}

fn main() {
    let root = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&root));
    println!("Part 2 = {}", part2(&root));
}
