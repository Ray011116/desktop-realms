use super::*;
use crate::atlas::Realm;
#[test]
fn personal_stock_and_tribulations() {
    let mut a = Realm::default();
    let r = &mut a.regions[0];
    r.bestow(1, 1, "造物").unwrap();
    assert_eq!(r.pills, 0);
    assert_eq!(r.disciples[0].life.pouch, 3);
    assert_eq!(r.disciples[1].life.pouch, 0);
    assert!(r.bestow(1, 999, "造物").is_err());
    let d = &mut r.disciples[0];
    d.founded = true;
    d.level = 13;
    d.life.years = 44;
    d.life.merit = 640;
    r.birthday(0, 240);
    assert_eq!(r.disciples[0].life.pouch, 1);
    assert_eq!(r.pills, 0);
    let d = &mut r.disciples[0];
    d.life.stage = 4;
    d.life.years = 499;
    d.life.age = 9100;
    r.pills = 8;
    r.birthday(0, 480);
    assert_eq!(r.pills, 6);
    assert!(r.milestones.iter().any(|e| e.text.contains("大天劫")));
}
#[test]
fn crisis_and_revival() {
    let mut a = Realm::default();
    let r = &mut a.regions[5];
    let last = r.next_id;
    r.land.population = 8;
    r.land.renown = 0;
    for y in 1..=3 {
        a.year(y * 240)
    }
    assert!(a.regions[5].land.dormant());
    assert!(a.valid());
    for y in 4..=40 {
        a.year(y * 240)
    }
    assert!(!a.regions[5].land.dormant());
    assert!(a.regions[5].disciples.iter().all(|d| d.life.uid >= last));
    assert!(!a.regions[5].land.former.is_empty());
    assert!(a.valid());
}
#[test]
#[ignore = "long-running balance report"]
fn balance_report() {
    let mut ages: [Vec<u32>; 8] = Default::default();
    let mut count = [0; 4];
    for seed in 1..=12 {
        let mut r = Realm::generate(seed, None);
        let mut seen = std::collections::HashSet::new();
        let years = if seed == 1 { 18000 } else { 800 };
        for y in 1..=years {
            for k in 1..=240 {
                r.advance((y - 1) * 240 + k)
            }
            assert!(r.valid());
            for (i, a) in r.regions.iter().enumerate() {
                for d in &a.disciples {
                    if d.founded && seen.insert((i, d.life.uid, d.life.stage)) {
                        ages[d.life.stage as usize].push(d.life.age)
                    }
                }
            }
            for n in r.history.iter().take_while(|n| n.tick == y * 240) {
                for (i, label) in ["荒废", "自立", "发现", "在"].iter().enumerate() {
                    if n.text.contains(label) {
                        count[i] += 1
                    }
                }
            }
        }
        println!(
            "seed={seed} years={years} populations {:?}",
            r.regions
                .iter()
                .map(|r| r.land.population)
                .collect::<Vec<_>>()
        );
    }
    for (i, a) in ages.iter_mut().enumerate() {
        a.sort();
        println!(
            "{} count={} min/median/max {:?}/{:?}/{:?}",
            cultivation::RANKS[i],
            a.len(),
            a.first(),
            a.get(a.len() / 2),
            a.last()
        );
        assert!(!a.is_empty());
    }
    println!("collapse, split, discovery, settlement {count:?}");
}
