fn get_distance(pattern: &str, start: char, end: char) -> usize {
    let start_idx = pattern
        .char_indices()
        .find(|&(_idx, c)| c == start)
        .unwrap()
        .0 as i32;
    let end_idx = pattern
        .char_indices()
        .find(|&(_idx, c)| c == end)
        .unwrap()
        .0 as i32;
    if end_idx - start_idx == 0 {
        return pattern.len();
    } else if end_idx - start_idx > 0 {
        return (end_idx - start_idx) as usize;
    } else {
        return (pattern.len() as i32 + end_idx - start_idx) as usize;
    }
}

fn optimal_path(input: &str, pattern: String) -> String {
    let mut out = String::new();
    let mut options: Vec<char> = input.to_owned().chars().collect();
    while !options.is_empty() {
        let mut start = 'r';
        if !out.is_empty() {
            start = out.chars().last().unwrap();
        }
        let mut max = ('$', 0, 0);
        for (idx, &c) in options.iter().enumerate() {
            let dist = get_distance(&pattern, start, c);
            if dist > max.1 {
                max = (c, dist, idx);
            }
        }
        out.push(max.0);
        options.remove(max.2);
    }
    out
}
fn total_distance(input: &str, pattern: String) -> usize {
    let mut distance = 0;
    let mut start = 0 as usize;
    for c in input.chars() {
        if c == pattern.chars().nth(start).unwrap() {
            start += 1;
            distance += 1;
            if start == pattern.len() {
                start = 0;
            }
        }
        while c != pattern.chars().nth(start).unwrap() {
            start += 1;
            distance += 1;
            if start == pattern.len() {
                start = 0;
            }
        }
    }
    distance
}
pub fn run() {
    let input = "ryyrvrbobvovorobrvvobbororboyvvrbobroboborovboryroyorrooorbborboboyooovrrorovrvbrrryooooorrbrorrrybyrrvyrbborooroooryboyvvybybrbrovyrrrobbrbyybrrvrrryovrovyyvyrrborobrvrobryyrborvovrrrroorrrvryryrryyovbvyboybvoorrbybbrvrbvooyoybborbybvboooorvoyrybrbbrrbbryobrrbrrbrrrooyrrrovvrbrrrbrobrobboyrrrbrororbvrrybvoyovyvbbbrooyvbrrooboobrbrbrborrrryrvborboororryvbrrbrrrbbyobbrryoovbbbyoobbryboobrrrborbbrorvyybvborvoorobrbyrrvbyorybbvbyobboryoorrbvorvbbbyvoryorybrbroobrorryyyroorbovbybrrbrrobbbbvorovryrovbrrrrybrorbryboorvboyrvoorrrbrbvovbbvrvrororobbbrrvroooyobvooyvrbrroyrrroryvrbboyrrvorooorybbyvorrorobbrorbborrbbbbvovryvbvbvvooybbboyyrbrvyvrroobobroyoorroyroovoobborrobyroobrboroooovoobbbvrorrrovrbrybbvbyobyrbbybrbyoroyobbbrvrvyrrobyoobrorvyoroborrorroryoyboyvooobbobyvvbyrbrrbbbrroroyrorbvororrooybobroobrrbbrrorbrboobrbobbrboyvvboooryrorvrvrbrbovrrrrbvrorrooroobyoobbyboryrvryrbbrorybyoooorbrrbobbyooryborybvbybrovobroyyovvvrvoyrovryvroybrvvyroyboooybooyorrorbrobobvoyoobyryyryvoobovbyybovybovoryrorrvrorrybyybrrboo";
    let pattern = "roygbv";
    let optimal = optimal_path(&input, pattern.into());
    let distance = total_distance(&optimal, pattern.into());
    println!("{:?}", distance);
    println!("{:?}", optimal);
}
