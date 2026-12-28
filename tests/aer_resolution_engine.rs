//! Shared Aether Revolt resolution contracts.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const fn optional_own_graveyard_type(kinds: u8) -> TargetSpec {
    TargetSpec {
        rule: TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
        min: 0,
        max: 1,
    }
}

const RESTORATION: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::Groups(&[
            optional_own_graveyard_type(16),
            optional_own_graveyard_type(32),
        ]),
        program: &[Instruction::ReturnAllTargetsToHand],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn repeated_graveyard_targets_move_the_exact_card_once() {
    let actor = Player::P0;
    let definition = Card::from_name("Grizzly Bears").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &RESTORATION)]);
    for same_target in [true, false] {
        let mut game = scenario(actor);
        put(&mut game, actor, "Encroaching Mycosynth", Zone::Battlefield);
        let source = spawn(&mut game, actor, definition, Zone::Battlefield);
        let enchantment = put(&mut game, actor, "Spirited Companion", Zone::Graveyard);
        let artifact = if same_target {
            enchantment
        } else {
            put(&mut game, actor, "Mind Stone", Zone::Graveyard)
        };
        let before = game.state.players[actor.index()].cards_left_graveyard_this_turn;
        act(
            &mut game,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        for target in [artifact, enchantment] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(target),
                },
            );
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.object_view(artifact).zone, Zone::Hand);
        assert_eq!(game.object_view(enchantment).zone, Zone::Hand);
        assert_eq!(
            game.state.players[actor.index()].cards_left_graveyard_this_turn - before,
            if same_target { 1 } else { 2 },
            "same target in two independent groups: {same_target}",
        );
    }
}
