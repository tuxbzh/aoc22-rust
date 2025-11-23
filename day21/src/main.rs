use std::collections::BTreeMap;

type Operation = (String, String, char);

fn parse_input(input: &str) -> (BTreeMap<String, Operation>, BTreeMap<String, isize>) {
    let mut operations = BTreeMap::new();
    let mut values = BTreeMap::new();

    input.lines().for_each(|l| {
        let mut sl = l.split(": ");
        let monkey = sl.next().unwrap().to_owned();
        let right = sl.next().unwrap();
        let mut rs = right.split(' ');
        let r1 = rs.next().unwrap();
        if let Some(r2) = rs.next() {
            let r3 = rs.next().unwrap();
            operations.insert(
                monkey,
                (r1.to_owned(), r3.to_owned(), r2.chars().next().unwrap()),
            );
        } else {
            let val = r1.parse().unwrap();
            values.insert(monkey, val);
        }
    });

    (operations, values)
}

fn part1(operations: &BTreeMap<String, Operation>, values: &BTreeMap<String, isize>) -> isize {
    let mut operations = operations.clone();
    let mut values = values.clone();

    while !values.contains_key("root") {
        let mut new_operations = BTreeMap::new();
        for (monkey, (l, r, op)) in operations.into_iter() {
            if values.contains_key(&l) && values.contains_key(&r) {
                let vl = *values.get(&l).unwrap();
                let vr = *values.get(&r).unwrap();
                let res = match op {
                    '+' => vl + vr,
                    '-' => vl - vr,
                    '*' => vl * vr,
                    '/' => vl / vr,
                    _ => unreachable!(),
                };
                values.insert(monkey, res);
            } else {
                new_operations.insert(monkey, (l, r, op));
            }
        }
        operations = new_operations;
    }

    *values.get("root").unwrap()
}

fn part2(operations: &BTreeMap<String, Operation>, values: &BTreeMap<String, isize>) -> isize {
    let mut operations = operations.clone();
    let mut values = values.clone();

    values.remove("humn");

    let mut modified = true;

    while modified {
        modified = false;
        let mut new_operations = BTreeMap::new();
        for (monkey, (l, r, op)) in operations.into_iter() {
            if values.contains_key(&l) && values.contains_key(&r) {
                let vl = *values.get(&l).unwrap();
                let vr = *values.get(&r).unwrap();
                let res = match op {
                    '+' => vl + vr,
                    '-' => vl - vr,
                    '*' => vl * vr,
                    '/' => vl / vr,
                    _ => unreachable!(),
                };
                values.insert(monkey, res);
                modified = true;
            } else {
                new_operations.insert(monkey, (l, r, op));
            }
        }
        operations = new_operations;
    }

    let root = operations.get("root").unwrap();

    let (mut val, mut monkey) = if values.contains_key(&root.0) {
        (*values.get(&root.0).unwrap(), root.1.clone())
    } else {
        (*values.get(&root.1).unwrap(), root.0.clone())
    };

    loop {
        if monkey == "humn" {
            return val;
        }
        values.insert(monkey.clone(), val);
        let (left_monkey, right_monkey, op) = operations.remove(&monkey).unwrap();
        let left_value = values.get(&left_monkey);
        let right_value = values.get(&right_monkey);

        match (op, left_value, right_value) {
            ('+', Some(lv), None) => {
                monkey = right_monkey;
                val -= *lv;
            }
            ('+', None, Some(rv)) => {
                monkey = left_monkey;
                val -= *rv;
            }
            ('-', Some(lv), None) => {
                monkey = right_monkey;
                val = *lv - val;
            }
            ('-', None, Some(rv)) => {
                monkey = left_monkey;
                val += *rv;
            }
            ('*', Some(lv), None) => {
                monkey = right_monkey;
                val /= *lv;
            }
            ('*', None, Some(rv)) => {
                monkey = left_monkey;
                val /= *rv;
            }
            ('/', Some(lv), None) => {
                monkey = right_monkey;
                val = *lv / val;
            }
            ('/', None, Some(rv)) => {
                monkey = left_monkey;
                val *= *rv;
            }
            _ => panic!(),
        }
    }
}

fn main() {
    let (operations, values) = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&operations, &values));
    println!("Part 2 = {}", part2(&operations, &values));
}
