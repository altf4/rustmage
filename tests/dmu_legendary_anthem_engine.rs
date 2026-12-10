//! Live legendary creature bonuses in actual and projected worlds.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::engine::{
    ability_world::CharacteristicWorld,
    characteristic_layers::AnimationTypeMode,
    funding::{FundingGoal, FundingState},
};
use rustmage_core::{cards::*, engine::*};
use support::*;

const ANTHEM: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledLegendaryCreatureScaling {
            value: StatValue::LegendaryCreaturesYouControl,
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    ..CardRules::EMPTY
};

const ANIMATION: AnimationSpec = AnimationSpec {
    artifact: false,
    creature_types: AnimationCreatureTypes::Unchanged,
    base: None,
    keywords: Keywords::NONE,
    duration: AnimationDuration::EndOfTurn,
};

#[test]
fn legendary_creature_recipients_and_counts_follow_live_characteristics_and_control() {
    let definition = Card::from_name("Hajar, Loyal Bodyguard").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ANTHEM)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Hand);
        let ally = put(
            &mut game,
            player,
            "Loran of the Third Path",
            Zone::Battlefield,
        );
        let enemy = put(
            &mut game,
            player.other(),
            "Bristly Bill, Spine Sower",
            Zone::Battlefield,
        );
        let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let artifact = put(&mut game, player, "The Endstone", Zone::Battlefield);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(stats(&game, source), (7, 7));
        assert_eq!(stats(&game, ally), (4, 3));
        assert_eq!(stats(&game, bear), (2, 2));
        assert_eq!(stats(&game, enemy), (2, 2));

        let mut transferred = game.clone();
        transferred.record_control(transferred.object_ref(source), player.other(), None);
        assert_eq!(stats(&transferred, source), (7, 7));
        assert_eq!(stats(&transferred, ally), (2, 1));
        assert_eq!(stats(&transferred, enemy), (4, 4));

        game.change_object_form(
            game.object_ref(bear),
            ANIMATION,
            AnimationTypeMode::AddLegendary,
        );
        assert_eq!(stats(&game, bear), (5, 5));
        game.change_object_form(
            game.object_ref(artifact),
            AnimationSpec {
                base: Some((3, 3)),
                ..ANIMATION
            },
            AnimationTypeMode::AddCreature,
        );
        assert_eq!(stats(&game, source), (9, 9));
        assert_eq!(stats(&game, artifact), (7, 7));

        game.phase_out_batch(&[ally]);
        assert_eq!(stats(&game, source), (8, 8));
        game.phase_in_for_untap(player);
        assert_eq!(stats(&game, source), (9, 9));
        let provider = game.object_ref(source);
        game.remove_abilities_exact(&[provider], provider, player, AnimationDuration::Permanent);
        assert_eq!(stats(&game, source), (5, 5));
        assert_eq!(stats(&game, artifact), (3, 3));
    }
}

#[test]
fn funding_projection_keeps_the_provider_and_recounts_staged_entries() {
    let definition = Card::from_name("Hajar, Loyal Bodyguard").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ANTHEM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, definition, Zone::Battlefield);
    let entrant = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Hand);
    let goal = FundingGoal {
        actor: player,
        source: None,
        reserve: None,
        required: [0; 6],
        generic: 0,
    };
    let world = FundingState::from_game(&game, &goal);
    assert!(world.resources.iter().any(|row| row.id == source));
    assert_eq!(world.power(source), 6);
    assert!(world.visit_entry_moves(
        vec![game.entry_move(entrant, Zone::Battlefield, false)],
        true,
        None,
        &mut |next| {
            assert_eq!(next.power(source), 7);
            assert_eq!(next.power(entrant), 14);
            true
        }
    ));
    assert_eq!(game.object_view(entrant).zone, Zone::Hand);
    assert_eq!(stats(&game, source), (6, 6));
}
