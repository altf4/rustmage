use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const CHECK: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsOrLegendary(32),
                skip: 1,
            },
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn live_kind_or_legendary_reads_the_resolving_token_characteristics() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &CHECK)]);
    let p = Player::P1;
    let mut root = scenario(p);
    let target = spawn(&mut root, p, Card::KaitoNinjaToken, Zone::Battlefield);
    let spell = spawn(&mut root, p, Card::GiantGrowth, Zone::Hand);
    cast(&mut root, spell, Some(Target::Card(target)));
    let saved = root.snapshot();
    for (name, qualifies) in [
        ("Grizzly Bears", false),
        ("Enduring Curiosity", true),
        ("Gisa, the Hellraiser", true),
    ] {
        let mut g = root.clone();
        let definition = Card::from_name(name).unwrap();
        g.apply_temporary_copy(
            g.object_ref(target),
            CopyRecipe::new(definition),
            CopyDeadline::EndOfTurn,
        );
        assert!(g.object_view(target).is_token());
        settle(&mut g);
        assert_eq!(
            g.counter_count(target, CounterKind::PlusOne),
            u64::from(qualifies)
        );
        g.restore(&saved).unwrap();
        assert_eq!(g.object_view(target).card, Card::KaitoNinjaToken);
    }
}
