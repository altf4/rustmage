use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const RETURN_PILES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            min: 0,
            max: 5,
            rule: TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: -1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            },
        }),
        &[
            Instruction::ExileTargetCardsRemember,
            Instruction::OpponentPartitionsRememberedExilesForBattlefield,
        ],
    ),
    ..CardRules::EMPTY
};

fn assign(game: &mut Game, id: CardId, pile: LibraryPile) {
    act(
        game,
        Action::AssignLibraryPile {
            object: game.object_ref(id),
            pile,
        },
    );
}

#[test]
fn public_exile_piles_follow_actual_exact_moves_and_the_two_independent_roles() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RETURN_PILES)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let own = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
        let other = put(&mut game, player.other(), "Llanowar Elves", Zone::Graveyard);
        let stale = put(&mut game, player, "Savannah Lions", Zone::Graveyard);
        let denied = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
        let unrelated = put(&mut game, player.other(), "Forest", Zone::Graveyard);
        let source = spawn(&mut game, player, Card::Shock, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(unrelated),
            },
        );
        for id in [own, foreign, other, stale, denied] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        game.move_object(stale, Zone::Exile);
        game.move_object(stale, Zone::Graveyard);
        let denied_ref = game.object_ref(denied);
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|row| row.set(Some(denied_ref)));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|row| row.set(None));
        assert_eq!(game.actor(), Some(player.other()));
        assert_eq!(
            game.state.pending,
            Pending::LinkedChoice {
                player: player.other()
            }
        );
        for viewer in [player, player.other()] {
            let view = game.observe(viewer).library_piles.unwrap();
            assert_eq!(
                view.remaining.iter().map(|row| row.id).collect::<Vec<_>>(),
                [own, foreign, other]
            );
            assert!(view.remaining.iter().all(|row| row.zone == Zone::Exile));
        }

        let mut empty = game.clone();
        for id in [own, foreign, other] {
            assign(&mut empty, id, LibraryPile::First);
        }
        act(
            &mut empty,
            Action::ChooseLibraryPile {
                pile: LibraryPile::Second,
            },
        );
        settle(&mut empty);
        assert!(
            [own, foreign, other]
                .into_iter()
                .all(|id| empty.object_view(id).zone == Zone::Graveyard)
        );

        assign(&mut game, own, LibraryPile::First);
        assign(&mut game, foreign, LibraryPile::First);
        assign(&mut game, other, LibraryPile::Second);
        assert_eq!(game.actor(), Some(player));
        act(
            &mut game,
            Action::ChooseLibraryPile {
                pile: LibraryPile::First,
            },
        );
        settle(&mut game);
        for id in [own, foreign] {
            assert_eq!(game.object_view(id).zone, Zone::Battlefield);
            assert_eq!(game.object_view(id).controller, player);
        }
        assert_eq!(game.object_view(foreign).owner, player.other());
        for id in [other, stale, denied, unrelated] {
            assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(game.object_view(other).owner, player.other());
    }
}

#[test]
fn unselected_and_all_illegal_graveyard_cohorts_open_no_partition() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RETURN_PILES)]);
    let player = Player::P0;
    for select in [false, true] {
        let mut game = scenario(player);
        let target = put(&mut game, player, "Bear Cub", Zone::Graveyard);
        let source = spawn(&mut game, player, Card::Shock, Zone::Hand);
        let targets = [Target::Card(target)];
        announce(&mut game, source, if select { &targets } else { &[] });
        if select {
            game.move_object(target, Zone::Exile);
            game.move_object(target, Zone::Graveyard);
        }
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
        assert!(game.observe(player).library_piles.is_none());
    }
}
