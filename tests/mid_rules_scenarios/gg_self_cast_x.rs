use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const X_SPELL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCast,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::ChosenX,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn self_cast_trigger_keeps_the_announced_x_if_the_creature_spell_is_countered() {
    let printed = Card::from_name("Shivan Devastator").unwrap();
    let _r = fixture_rules::activate(&[(printed, &X_SPELL)]);
    let p = Player::P0;
    for x in [0, 2] {
        let mut base = scenario(p);
        let creature = spawn(&mut base, p, printed, Zone::Hand);
        act(&mut base, Action::AnnounceCast { card: creature });
        act(&mut base, Action::ChooseX { value: x });
        pay(&mut base);
        assert_eq!(base.state.stack.len(), 2);
        let spell = base
            .state
            .stack
            .iter()
            .find(|item| item.cast.is_some())
            .unwrap()
            .id;
        for countered in [false, true] {
            let mut g = base.clone();
            if countered {
                let counter = put(&mut g, p.other(), "Essence Scatter", Zone::Hand);
                act(&mut g, Action::Pass);
                cast(&mut g, counter, Some(Target::Stack(spell)));
            }
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].life, 20 + i128::from(x));
            assert_eq!(
                g.object_view(creature).zone,
                if countered {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        }
    }
}
