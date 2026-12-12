use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const PUT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::creature_you_control(),
            predicate: &TargetPredicate::WithoutCounter(CounterKind::PlusOne),
        }),
        &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn absence_means_the_specified_kind_and_is_checked_again_at_resolution() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &PUT)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let blocked = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.add_counter(host, CounterKind::Shield, 1);
    g.add_counter(blocked, CounterKind::PlusOne, 1);
    let spell = spawn(&mut g, p, Card::GiantGrowth, Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    for card in [foreign, blocked] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    let target = Action::ChooseTarget {
        target: Target::Card(host),
    };
    let checkpoint = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == target).unwrap();
    let mut branch = g.clone();
    branch.apply_index(p, branch.revision(), index).unwrap();
    act(&mut g, target);
    assert_eq!(g.snapshot(), branch.snapshot());
    pay(&mut g);
    let mut invalid = g.clone();
    invalid.add_counter(host, CounterKind::PlusOne, 1);
    settle(&mut invalid);
    assert_eq!(invalid.counter_count(host, CounterKind::PlusOne), 1);
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(host, CounterKind::Shield), 1);
    branch.restore(&checkpoint).unwrap();
    assert_eq!(branch.counter_count(host, CounterKind::PlusOne), 0);
}
