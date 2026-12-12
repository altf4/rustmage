//! Historian's Wisdom compares current power when entering and resolving.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Attached,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 2,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::LiveBonus(0, BONUS)],
}];
const WISDOM: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | 16,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))),
    aura: Some(AuraSpec {
        kinds: 1 | 16,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::AttachedCreatureHasGreatestPower,
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn attached_creature_can_tie_for_greatest_power_and_must_still_qualify() {
    let definition = Card::from_name("Maze's Mantle").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &WISDOM)]);
    let player = Player::P1;
    for (host, starting_counters, triggers) in [
        ("Grizzly Bears", 1, true),
        ("Grizzly Bears", 2, false),
        ("Prophetic Prism", 0, false),
    ] {
        let mut game = scenario(player);
        let recipient = put(&mut game, player.other(), host, Zone::Battlefield);
        let rival = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        if starting_counters != 0 {
            game.add_counter(rival, CounterKind::PlusOne, starting_counters);
        }
        let aura = put(&mut game, player, "Maze's Mantle", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(recipient)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.stack.len(), usize::from(triggers));
        if triggers {
            assert_eq!(game.stats(recipient).power, 4);
            let checkpoint = game.snapshot();
            let mut pumped = game.clone();
            pumped.add_counter(rival, CounterKind::PlusOne, 1);
            settle(&mut pumped);
            assert_eq!(
                pumped.state.players[player.index()].cards_drawn_this_turn,
                0
            );
            let mut removed = game.clone();
            removed.move_object(recipient, Zone::Hand);
            removed.move_object(recipient, Zone::Battlefield);
            settle(&mut removed);
            assert_eq!(
                removed.state.players[player.index()].cards_drawn_this_turn,
                0
            );
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
            game.restore(&checkpoint).unwrap();
            game.move_object(rival, Zone::Hand);
            game.move_object(aura, Zone::Graveyard);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
        }
    }
}
