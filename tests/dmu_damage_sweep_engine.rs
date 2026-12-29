//! A single damage event can affect different sets of players and permanents.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::characteristic_layers::AnimationTypeMode;
use rustmage_core::{cards::*, engine::*};

const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(2),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Opponent),
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    ),
    ..CardRules::EMPTY
};

const REDIRECT: ReplacementSpec = ReplacementSpec::RedirectControlledDamageToSource;
const REDIRECTOR: CardRules = CardRules {
    effect: Effect::Creature(3, 20),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REDIRECT)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn the_mixed_cohort_is_one_event_for_redirection_and_shield_prevention() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &SWEEP), (Card::HillGiant, &REDIRECTOR)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let foe = player.other();
        let redirector = put(&mut game, foe, "Hill Giant", Zone::Battlefield);
        let their_creature = put(&mut game, foe, "Bear Cub", Zone::Battlefield);
        put(&mut game, foe, "Swiftfoot Boots", Zone::Battlefield);
        let ours = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        for shield in [false, true] {
            let mut branch = game.clone();
            if shield {
                branch.add_counter(redirector, CounterKind::Shield, 1);
            }
            cast(&mut branch, spell, None);
            settle(&mut branch);
            assert_eq!(
                branch.object_view(redirector).damage,
                if shield { 0 } else { 6 }
            );
            assert_eq!(branch.counter_count(redirector, CounterKind::Shield), 0);
            assert_eq!(branch.object_view(their_creature).damage, 0);
            assert_eq!(branch.object_view(ours).zone, Zone::Graveyard);
            assert_eq!(branch.state.players[player.index()].life, 20);
            assert_eq!(branch.state.players[foe.index()].life, 20);
        }
    }
}

#[test]
fn the_sweep_uses_live_creature_types_and_only_damages_the_selected_player() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SWEEP)]);
    let player = Player::P0;
    let foe = player.other();
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let animated = put(&mut game, player, "Forest", Zone::Battlefield);
    let walker = put(&mut game, foe, "Chandra, Flameshaper", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let creature = put(&mut game, foe, "Aegis Turtle", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    game.change_object_form(
        game.object_ref(animated),
        AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: Some((3, 3)),
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        AnimationTypeMode::AddCreature,
    );
    assert_eq!(game.current_kinds(animated) & 3, 3);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(animated).damage, 2);
    assert_eq!(game.object_view(creature).damage, 2);
    assert_eq!(game.object_view(forest).damage, 0);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[foe.index()].life, 18);
}
