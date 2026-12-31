//! A controller-based payment can outlive the targeted spell.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const TAX: &[Instruction] = &[Instruction::CounterRelatedUnlessDiscard { alternative: None }];
const BY_SPELL: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Opponent,
            spells_only: true,
        },
        TAX,
    )],
    ..CardRules::EMPTY
};
const WARD: CardRules = CardRules {
    triggers: &[TriggeredAbility::untargeted(TriggerCondition::Ward, TAX)],
    ..BY_SPELL
};

#[test]
fn a_departed_spell_keeps_its_last_discard_payer_while_ward_keeps_the_triggering_player() {
    let caster = Player::P0;
    let new = caster.other();
    for (rules, payer) in [(&WARD, caster), (&BY_SPELL, new)] {
        let _rules = fixture_rules::activate(&[(Card::HillGiant, rules)]);
        let mut game = scenario(caster);
        let giant = spawn(&mut game, new, Card::HillGiant, Zone::Battlefield);
        let one = put(&mut game, caster, "Forest", Zone::Hand);
        let two = put(&mut game, new, "Island", Zone::Hand);
        let spell = put(&mut game, caster, "Shock", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(giant)));
        let victim = game.state.stack[0].id;
        assert_eq!(game.state.stack[1].related_stack.unwrap().id, victim);
        game.change_controller(game.object_ref(spell), new);
        assert_eq!(game.state.stack[0].controller, new);
        for departed in [false, true] {
            let mut branch = game.clone();
            if departed {
                assert!(branch.counter_stack_item(victim, false));
                assert_eq!(branch.object_view(spell).zone, Zone::Graveyard);
            }
            act(&mut branch, Action::Pass);
            act(&mut branch, Action::Pass);
            assert_eq!(branch.actor(), Some(payer), "departed={departed}");
            let (chosen, other) = if payer == caster {
                (one, two)
            } else {
                (two, one)
            };
            reject(&mut branch, Action::Discard { card: other });
            act(&mut branch, Action::Discard { card: chosen });
            settle(&mut branch);
            assert_eq!(branch.object_view(chosen).zone, Zone::Graveyard);
            assert_eq!(branch.object_view(other).zone, Zone::Hand);
            assert_eq!(
                branch.object_view(giant).damage,
                if departed { 0 } else { 2 }
            );
        }
    }
}
