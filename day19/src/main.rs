use std::collections::HashMap;

use regex::Regex;

#[derive(Debug)]
struct Blueprint {
    ore_robot: usize,
    clay_robot: usize,
    obsidian_robot: (usize, usize),
    geode_robot: (usize, usize),
}

#[derive(Debug, Clone)]
enum Construction {
    OreRobot,
    ClayRobot,
    ObsidianRobot,
    GeodeRobot,
    None,
}

#[derive(Debug, Clone)]
struct State {
    time: usize, // Start of # minute
    ore: usize,
    clay: usize,
    obsidian: usize,
    geode: usize,
    ore_robot: usize,
    clay_robot: usize,
    obsidian_robot: usize,
    geode_robot: usize,
    construction: Construction,
}

impl Default for State {
    fn default() -> Self {
        Self {
            time: 1,
            ore: 0,
            clay: 0,
            obsidian: 0,
            geode: 0,
            ore_robot: 1,
            clay_robot: 0,
            obsidian_robot: 0,
            geode_robot: 0,
            construction: Construction::None,
        }
    }
}

fn next_states(
    current_state: &State,
    blueprint: &Blueprint,
    cache: &mut HashMap<(usize, usize, usize, usize, usize, usize, usize, usize), usize>,
) -> Vec<State> {
    let mut res = Vec::new();
    let template = State {
        time: current_state.time + 1,
        ore: current_state.ore + current_state.ore_robot,
        clay: current_state.clay + current_state.clay_robot,
        obsidian: current_state.obsidian + current_state.obsidian_robot,
        geode: current_state.geode + current_state.geode_robot,
        ore_robot: if matches!(current_state.construction, Construction::OreRobot) {
            current_state.ore_robot + 1
        } else {
            current_state.ore_robot
        },
        clay_robot: if matches!(current_state.construction, Construction::ClayRobot) {
            current_state.clay_robot + 1
        } else {
            current_state.clay_robot
        },
        obsidian_robot: if matches!(current_state.construction, Construction::ObsidianRobot) {
            current_state.obsidian_robot + 1
        } else {
            current_state.obsidian_robot
        },
        geode_robot: if matches!(current_state.construction, Construction::GeodeRobot) {
            current_state.geode_robot + 1
        } else {
            current_state.geode_robot
        },
        construction: Construction::None,
    };

    if let Some(oldtime) = cache.get(&(
        template.ore,
        template.clay,
        template.obsidian,
        template.geode,
        template.ore_robot,
        template.clay_robot,
        template.obsidian_robot,
        template.geode_robot,
    )) {
        if *oldtime <= template.time {
            return Vec::new();
        }
    }

    cache.insert(
        (
            template.ore,
            template.clay,
            template.obsidian,
            template.geode,
            template.ore_robot,
            template.clay_robot,
            template.obsidian_robot,
            template.geode_robot,
        ),
        template.time,
    );

    // Build Geode robot?
    if template.ore >= blueprint.geode_robot.0 && template.obsidian >= blueprint.geode_robot.1 {
        res.push(State {
            ore: template.ore - blueprint.geode_robot.0,
            obsidian: template.obsidian - blueprint.geode_robot.1,
            construction: Construction::GeodeRobot,
            ..template
        });
    } else {
        // Build Ore robot?
        if template.ore >= blueprint.ore_robot
            && template.ore_robot
                < blueprint
                    .ore_robot
                    .max(blueprint.clay_robot)
                    .max(blueprint.obsidian_robot.0)
                    .max(blueprint.geode_robot.0)
        {
            res.push(State {
                ore: template.ore - blueprint.ore_robot,
                construction: Construction::OreRobot,
                ..template
            });
        }

        // Build Clay robot?
        if template.ore >= blueprint.clay_robot && template.clay_robot < blueprint.obsidian_robot.1
        {
            res.push(State {
                ore: template.ore - blueprint.clay_robot,
                construction: Construction::ClayRobot,
                ..template
            });
        }

        // Build Obsidian robot?
        if template.ore >= blueprint.obsidian_robot.0
            && template.clay >= blueprint.obsidian_robot.1
            && template.obsidian_robot < blueprint.geode_robot.1
        {
            res.push(State {
                ore: template.ore - blueprint.obsidian_robot.0,
                clay: template.clay - blueprint.obsidian_robot.1,
                construction: Construction::ObsidianRobot,
                ..template
            });
        }
    }

    // Build nothing only if we cannot build all the robots
    if !(template.ore >= blueprint.ore_robot
        && template.ore >= blueprint.clay_robot
        && template.ore >= blueprint.obsidian_robot.0
        && template.clay >= blueprint.obsidian_robot.1
        && template.ore >= blueprint.geode_robot.0
        && template.obsidian >= blueprint.geode_robot.1)
    {
        res.push(template);
    }

    res
}

fn max_geode(blueprint: &Blueprint, stop: usize) -> usize {
    let mut states_to_explore = vec![State::default()];
    let mut max_geodes = 0;
    let mut cache = HashMap::new();

    while let Some(state) = states_to_explore.pop() {
        let next_states = next_states(&state, blueprint, &mut cache);
        for ns in next_states {
            if ns.time == stop + 1 {
                max_geodes = max_geodes.max(ns.geode);
            } else {
                states_to_explore.push(ns);
            }
        }
    }

    max_geodes
}

fn part1(blueprints: &[Blueprint]) -> usize {
    blueprints
        .iter()
        .enumerate()
        .map(|(i, bp)| (i + 1) * max_geode(bp, 24))
        .sum()
}

fn part2(blueprints: &[Blueprint]) -> usize {
    blueprints
        .iter()
        .take(3)
        .map(|bp| max_geode(bp, 32))
        .product()
}

fn parse_input(input: &str) -> Vec<Blueprint> {
    let re = Regex::new(r"^Blueprint \d+: Each ore robot costs (\d+) ore. Each clay robot costs (\d+) ore. Each obsidian robot costs (\d+) ore and (\d+) clay. Each geode robot costs (\d+) ore and (\d+) obsidian.$").unwrap();
    input
        .lines()
        .filter_map(|l| {
            re.captures(l).map(|c| Blueprint {
                ore_robot: c[1].parse().unwrap(),
                clay_robot: c[2].parse().unwrap(),
                obsidian_robot: (c[3].parse().unwrap(), c[4].parse().unwrap()),
                geode_robot: (c[5].parse().unwrap(), c[6].parse().unwrap()),
            })
        })
        .collect()
}

fn main() {
    let blueprints = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&blueprints));
    println!("Part 2 = {}", part2(&blueprints));
}
