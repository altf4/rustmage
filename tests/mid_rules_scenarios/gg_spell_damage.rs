use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const PREVENT: ReplacementSpec = ReplacementSpec::PreventSpellDamageToYouOrOtherPermanent;
const ADD: ReplacementSpec = ReplacementSpec::SpellDamageToOpponentPlus(1);
const REM: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, PREVENT)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(1, ADD)],
        },
    ],
    extras: &CardExtras {
        replacement_effects: &[PREVENT, ADD],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const UNPREVENTABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DamageCannotBePreventedThisTurn],
    ),
    ..CardRules::EMPTY
};
#[test]
fn either_players_spell_checks_the_recipient_and_prevention_excludes_its_provider() {
    let _r = fixture_rules::activate(&[
        (Card::GrizzlyBears, &REM),
        (Card::Divination, &UNPREVENTABLE),
    ]);
    let p = Player::P0;
    for caster in [p, p.other()] {
        let mut g = scenario(caster);
        let rem = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let ally = put(&mut g, p, "Serra Angel", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
        let spell = put(&mut g, caster, "Shock", Zone::Hand);
        for (target, damage) in [
            (Target::Player(p), 0),
            (Target::Player(p.other()), 3),
            (Target::Card(rem), 2),
            (Target::Card(ally), 0),
            (Target::Card(enemy), 3),
        ] {
            let mut branch = g.clone();
            let before = branch.state.players[p.index()].life;
            cast(&mut branch, spell, Some(target));
            settle(&mut branch);
            match target {
                Target::Player(player) => {
                    assert_eq!(branch.state.players[player.index()].life, before - damage)
                }
                Target::Card(id) => assert_eq!(branch.object_view(id).damage, damage),
                _ => unreachable!(),
            }
        }
        let break_shield = put(&mut g, caster, "Divination", Zone::Hand);
        cast(&mut g, break_shield, None);
        settle(&mut g);
        cast(&mut g, spell, Some(Target::Player(p)));
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, 18);
    }
}
#[test]
fn a_bite_spell_has_a_creature_damage_source_and_ignores_both_spell_modifiers() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &REM)]);
    let p = Player::P0;
    for caster in [p, p.other()] {
        let mut g = scenario(caster);
        put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let hitter = put(&mut g, caster, "Bear Cub", Zone::Battlefield);
        let target = put(&mut g, caster.other(), "Serra Angel", Zone::Battlefield);
        let bite = put(&mut g, caster, "Bite Down", Zone::Hand);
        announce(&mut g, bite, &[Target::Card(hitter), Target::Card(target)]);
        settle(&mut g);
        assert_eq!(g.object_view(target).damage, 2);
    }
}
