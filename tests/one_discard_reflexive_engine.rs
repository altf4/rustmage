use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const DISCARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DiscardOneReflexiveManaValue(0),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MovedCount,
                minimum: 1,
                skip: 1,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_mana_value_discard_records_whether_it_happened_independently_of_its_reflexive_trigger() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &DISCARD)]);
    for with_card in [false, true] {
        let player = Player::P1;
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, opt, Zone::Hand);
        let discarded = with_card.then(|| put(&mut game, player, "Forest", Zone::Hand));
        cast(&mut game, spell, None);
        if let Some(card) = discarded {
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Discard { card });
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        settle(&mut game);
        let player = &game.state.players[player.index()];
        assert_eq!(player.life, if with_card { 21 } else { 20 });
        assert_eq!(player.cards_drawn_this_turn, u64::from(with_card));
    }
}
