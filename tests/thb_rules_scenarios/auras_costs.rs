//! Added generic costs from live, granted and duration-limited abilities.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, object};
use rustmage_core::{cards::*, engine::*};

const TARGET_TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPermanentTargetTax {
            kinds: 1 | 32,
            generic: 1,
        }],
    }],
    ..CardRules::EMPTY
};

const TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(object(1 | 32)),
            TargetSpec::one(object(1 | 32)),
        ]),
        &[
            Instruction::Tap,
            Instruction::SelectGroup(1),
            Instruction::Tap,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_surviving_grant_counts_once_per_target_even_when_both_types_match() {
    let _scope = fixture_rules::activate(&[(Card::GoblinPiker, &TARGET_TAX), (Card::Shock, &TWO)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let them = p.other();
    let first = spawn(&mut g, them, Card::GoblinPiker, Zone::Battlefield);
    let dual = put(&mut g, them, "Bamboo Grove Archer", Zone::Battlefield);
    let ally = put(&mut g, them, "Glorious Anthem", Zone::Battlefield);
    let own = spawn(&mut g, p, Card::GoblinPiker, Zone::Battlefield);
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    let pick = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    let check = |g: &Game, a, b, tax| {
        let mut child = g.clone();
        child.state.players[p.index()].mana = [0, 0, 0, 1, 0, tax];
        branch(&mut child, Action::AnnounceCast { card: spell });
        branch(&mut child, pick(a));
        branch(&mut child, pick(b));
        pay(&mut child);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
    };
    check(&g, dual, dual, 1);
    check(&g, first, ally, 2);
    check(&g, dual, own, 1);
    let exact = g.object_ref(dual);
    g.remove_abilities_exact(&[exact], exact, p, AnimationDuration::Permanent);
    check(&g, dual, dual, 0);
    spawn(&mut g, them, Card::GoblinPiker, Zone::Battlefield);
    check(&g, dual, dual, 1);
    check(&g, ally, dual, 3);
    let mut short = g.clone();
    short.state.players[p.index()].mana = [0, 0, 0, 1, 0, 2];
    branch(&mut short, Action::AnnounceCast { card: spell });
    branch(&mut short, pick(ally));
    reject(&mut short, pick(dual));
    branch(&mut short, pick(ally));
    pay(&mut short);
    let provider = g.object_ref(first);
    g.remove_abilities_exact(&[provider], provider, p, AnimationDuration::Permanent);
    check(&g, ally, dual, 2);
    check(&g, first, own, 0);
}
