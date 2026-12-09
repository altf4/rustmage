use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RECIPIENT_STAT: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStatsByRecipientStat {
            value: StatValue::GraveyardCards,
            factor: Stats {
                power: -1,
                toughness: 0,
            },
        }],
    }],
    ..CardRules::EMPTY
};
const ENTRANT_THRESHOLD: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureEntersYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::EnteringPower,
                minimum: 3,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::PutCountersOnEventPermanent {
                kind: CounterKind::PlusOne,
                amount: 2,
            },
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn attachment_scaling_follows_the_attached_creatures_current_controller() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &RECIPIENT_STAT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let own_card = put(&mut game, p, "Forest", Zone::Graveyard);
    let opposite_card = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    put(&mut game, p.other(), "Forest", Zone::Graveyard);
    let creature = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, p, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (0, 2));
    game.move_object(opposite_card, Zone::Exile);
    assert_eq!(stats(&game, creature), (1, 2));
    put(&mut game, p.other(), "Forest", Zone::Graveyard);
    put(&mut game, p.other(), "Forest", Zone::Graveyard);
    assert_eq!(stats(&game, creature), (-1, 2));
    game.change_controller(game.object_ref(creature), p);
    assert_eq!(stats(&game, creature), (1, 2));
    game.move_object(own_card, Zone::Hand);
    assert_eq!(stats(&game, creature), (2, 2));
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(creature))
    );
}

#[test]
fn exact_entrant_threshold_uses_live_power_or_departure_power() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Impact Tremors").unwrap(),
        &ENTRANT_THRESHOLD,
    )]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Impact Tremors", Zone::Battlefield);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.on_battlefield(creature));
    assert_eq!(game.state.stack.len(), 1);

    let mut small = game.clone();
    settle(&mut small);
    assert_eq!(small.counter_count(creature, CounterKind::PlusOne), 2);
    assert_eq!(small.state.players[p.index()].cards_drawn_this_turn, 0);

    game.add_counter(creature, CounterKind::PlusOne, 1);
    let mut big = game.clone();
    settle(&mut big);
    assert_eq!(big.counter_count(creature, CounterKind::PlusOne), 1);
    assert_eq!(big.state.players[p.index()].cards_drawn_this_turn, 1);

    game.move_object(creature, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
}
