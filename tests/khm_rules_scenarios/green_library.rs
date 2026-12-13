//! Zone-aware creature searches and post-mill recovery.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SEARCH_ON_DEATH: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Search(SearchSpec {
            filter: SearchFilter::CreaturePowerOrToughnessAtLeast(6),
            maximum: 1,
            destination: SearchDestination::Hand,
            tapped: false,
            reveal: true,
        })],
    }],
    ..CardRules::EMPTY
};

fn apply_both(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let actor = indexed.actor().unwrap();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

#[test]
fn death_search_accepts_either_stat_and_all_zone_cdas_and_reveals_only_the_found_card() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SEARCH_ON_DEATH)]);
    for (player, previous_creatures) in [(Player::P0, 4), (Player::P1, 5)] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let power = put(&mut game, player, "Shakedown Heavy", Zone::Library);
        let toughness = put(&mut game, player, "Rune-Sealed Wall", Zone::Library);
        let dynamic = put(&mut game, player, "Old Stickfingers", Zone::Library);
        let small = put(&mut game, player, "Shivan Dragon", Zone::Library);
        let vehicle = put(&mut game, player, "Thundersteel Colossus", Zone::Library);
        let wrong_owner = put(&mut game, opponent, "Shakedown Heavy", Zone::Library);
        for _ in 0..previous_creatures {
            put(&mut game, player, "Bear Cub", Zone::Graveyard);
        }
        let removal = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(source)));
        for _ in 0..8 {
            if matches!(game.state.pending, Pending::EffectSearch { .. }) {
                break;
            }
            choose(&mut game, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.actor(), Some(player));
        assert!(game.observe(player).search_choice.unwrap().reveal);
        assert!(game.observe(opponent).search_choice.is_none());
        let actions = game.legal_actions();
        for card in [power, toughness] {
            assert!(actions.contains(&Action::ChooseSearch { card }));
        }
        for card in [small, vehicle, wrong_owner] {
            reject(&mut game, Action::ChooseSearch { card });
        }
        let qualifies = previous_creatures + 1 >= 6;
        assert_eq!(
            actions.contains(&Action::ChooseSearch { card: dynamic }),
            qualifies
        );
        if !qualifies {
            reject(&mut game, Action::ChooseSearch { card: dynamic });
        }
        let rng = game.state.rng;
        let mut failed_to_find = game.clone();
        act(&mut failed_to_find, Action::FinishSearch);
        assert!(failed_to_find.observe(opponent).zone_reveals.is_empty());
        assert_ne!(failed_to_find.state.rng, rng);

        let found = if qualifies { dynamic } else { toughness };
        apply_both(&mut game, Action::ChooseSearch { card: found });
        assert!(game.observe(opponent).zone_reveals.is_empty());
        apply_both(&mut game, Action::FinishSearch);
        assert_eq!(game.object_view(found).zone, Zone::Hand);
        assert_eq!(
            game.observe(opponent).zone_reveals,
            [ZoneRevealView {
                card: game.object_view(found).card,
                owner: player,
                from: Zone::Library,
            }]
        );
        assert_ne!(game.state.rng, rng);
    }
}
