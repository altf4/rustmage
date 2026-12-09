//! Public library piles split by the opponent of a live-domain trigger's controller.
mod support;

use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};
use support::*;

const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::OpponentPartitionsRevealedLibraryPiles(AmountValue::Stat(
                StatValue::ControllerDomain,
            )),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

fn start_combat_trigger(game: &mut Game, player: Player) -> CardId {
    let attacker = put(game, player, "Hill Giant", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    for _ in 0..20 {
        if game.state.stack.last().is_some_and(|item| {
            item.controller == player && item.source.is_some_and(|source| source.id == attacker)
        }) {
            return attacker;
        }
        match game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::Blockers => act(game, Action::FinishBlockers),
            ref pending => panic!("unexpected combat choice: {pending:?}"),
        }
    }
    panic!("combat-damage trigger did not reach the stack");
}

fn resolve_trigger(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn assign(object: ObjectRef, pile: LibraryPile) -> Action {
    Action::AssignLibraryPile { object, pile }
}

fn choose_pile(pile: LibraryPile) -> Action {
    Action::ChooseLibraryPile { pile }
}

fn shown(view: Vec<ObjectView>) -> Vec<ObjectRef> {
    view.into_iter().map(|object| object.reference).collect()
}

#[test]
fn actual_combat_uses_live_domain_and_preserves_the_public_cohort_across_owned_choices() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    for player in [Player::P0, Player::P1] {
        let rival = player.other();
        let mut game = scenario(player);
        let dual = put(&mut game, player, "Hedge Maze", Zone::Battlefield);
        let forest = put(&mut game, player, "Forest", Zone::Battlefield);
        put(&mut game, rival, "Mountain", Zone::Battlefield);
        let hidden_hand = put(&mut game, player, "Short Bow", Zone::Hand);
        let hidden_library = put(&mut game, player, "Shock", Zone::Library);
        let [last, middle, first] = ["Forest", "Grizzly Bears", "Opt"]
            .map(|name| put(&mut game, player, name, Zone::Library))
            .map(|id| game.object_ref(id));

        let attacker = start_combat_trigger(&mut game, player);
        let plains = put(&mut game, player, "Plains", Zone::Battlefield);
        game.move_object(attacker, Zone::Graveyard);
        resolve_trigger(&mut game);
        assert_eq!(game.actor(), Some(rival));
        assert_eq!(game.state.players[rival.index()].life, 15);
        for viewer in [player, rival] {
            let observation = game.observe(viewer);
            let view = observation.library_piles.unwrap();
            assert_eq!(view.controller, player);
            assert!(!view.choosing);
            assert_eq!(shown(view.remaining), [first, middle, last]);
            assert_eq!(observation.zone_reveals.len(), 3);
            assert!(
                observation
                    .zone_reveals
                    .iter()
                    .all(|reveal| reveal.owner == player && reveal.from == Zone::Library)
            );
            assert!(
                !observation
                    .objects
                    .iter()
                    .any(|object| object.id == hidden_library)
            );
        }
        assert!(
            !game
                .observe(rival)
                .objects
                .iter()
                .any(|object| object.id == hidden_hand)
        );

        let checkpoint = game.snapshot();
        let choice = assign(middle, LibraryPile::First);
        let index = game
            .legal_actions()
            .iter()
            .position(|entry| entry == &choice)
            .unwrap();
        let mut indexed = game.clone();
        reject(&mut game, choose_pile(LibraryPile::First));
        let hidden_ref = game.object_ref(hidden_library);
        reject(&mut game, assign(hidden_ref, LibraryPile::First));
        reject(&mut game, assign(first, LibraryPile::FaceDown));
        assert_eq!(game.apply(player, choice.clone()), Err(Error::WrongActor));
        assert_eq!(game.snapshot(), checkpoint);
        indexed.apply_index(rival, game.revision(), index).unwrap();
        act(&mut game, choice.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        reject(&mut game, choice);
        let partially_split = game.snapshot();

        // Resolution offers no priority here. This fixture changes the live
        // domain under the suspended program to detect an accidental re-query.
        for id in [dual, forest, plains] {
            game.move_object(id, Zone::Graveyard);
        }
        act(&mut game, assign(first, LibraryPile::Second));
        act(&mut game, assign(last, LibraryPile::Second));
        assert_eq!(game.actor(), Some(player));
        for viewer in [player, rival] {
            let view = game.observe(viewer).library_piles.unwrap();
            assert!(view.choosing);
            assert!(view.remaining.is_empty());
            let [first_pile, second_pile] = view.revealed_piles.unwrap();
            assert_eq!(shown(first_pile), [middle]);
            assert_eq!(shown(second_pile), [first, last]);
        }
        reject(&mut game, choose_pile(LibraryPile::FaceUp));
        let selected = choose_pile(LibraryPile::Second);
        let index = game
            .legal_actions()
            .iter()
            .position(|entry| entry == &selected)
            .unwrap();
        let mut finish_indexed = game.clone();
        finish_indexed
            .apply_index(player, game.revision(), index)
            .unwrap();
        act(&mut game, selected);
        settle(&mut game);
        settle(&mut finish_indexed);
        assert_eq!(game.snapshot(), finish_indexed.snapshot());
        for reference in [first, last] {
            let id = reference.card;
            assert_eq!(game.object_view(id).zone, Zone::Hand);
            assert!(
                game.observe(rival)
                    .known_hand
                    .contains(&game.object_ref(id))
            );
            assert_ne!(game.object_ref(id), reference);
        }
        assert_eq!(game.object_view(middle.card).zone, Zone::Graveyard);
        assert_eq!(game.object_view(hidden_library).zone, Zone::Library);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert!(game.observe(rival).library_piles.is_none());

        indexed.restore(&partially_split).unwrap();
        assert_eq!(indexed.snapshot(), partially_split);
        act(&mut indexed, assign(first, LibraryPile::First));
        act(&mut indexed, assign(last, LibraryPile::Second));
        act(&mut indexed, choose_pile(LibraryPile::First));
        settle(&mut indexed);
        assert_eq!(indexed.object_view(first.card).zone, Zone::Hand);
        assert_eq!(indexed.object_view(middle.card).zone, Zone::Hand);
        assert_eq!(indexed.object_view(last.card).zone, Zone::Graveyard);
    }
}

#[test]
fn either_pile_can_be_empty_and_the_controller_can_take_it() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let player = Player::P0;
    for full in [LibraryPile::First, LibraryPile::Second] {
        let empty = if full == LibraryPile::First {
            LibraryPile::Second
        } else {
            LibraryPile::First
        };
        let mut game = scenario(player);
        put(&mut game, player, "Forest", Zone::Battlefield);
        put(&mut game, player, "Mountain", Zone::Battlefield);
        while let Some(id) = game.state.players[player.index()].library.last().copied() {
            game.move_object(id, Zone::Graveyard);
        }
        let id = put(&mut game, player, "Opt", Zone::Library);
        let reference = game.object_ref(id);
        start_combat_trigger(&mut game, player);
        resolve_trigger(&mut game);

        let visible = game.observe(player.other()).library_piles.unwrap();
        assert_eq!(shown(visible.remaining), [reference]);
        for pile in [full, empty] {
            assert!(game.legal_actions().contains(&assign(reference, pile)));
        }
        act(&mut game, assign(reference, full));
        assert_eq!(game.actor(), Some(player));
        assert_eq!(
            game.legal_actions()
                .into_iter()
                .filter(|action| *action != Action::Concede)
                .collect::<Vec<_>>(),
            [
                choose_pile(LibraryPile::First),
                choose_pile(LibraryPile::Second)
            ]
        );
        let mut take_full = game.clone();
        act(&mut take_full, choose_pile(full));
        assert_eq!(take_full.object_view(id).zone, Zone::Hand);
        assert!(
            take_full
                .observe(player.other())
                .known_hand
                .contains(&take_full.object_ref(id))
        );
        act(&mut game, choose_pile(empty));
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        assert!(game.observe(player.other()).known_hand.is_empty());
        assert_eq!(game.state.players[player.index()].life, 21);
    }
}

#[test]
fn zero_reveals_continue_without_a_partition_choice() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let player = Player::P1;
    for empty_library in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player.other(), "Plains", Zone::Battlefield);
        if empty_library {
            put(&mut game, player, "Forest", Zone::Battlefield);
            while let Some(id) = game.state.players[player.index()].library.last().copied() {
                game.move_object(id, Zone::Graveyard);
            }
        }
        let before = game.state.players[player.index()].library.len();
        start_combat_trigger(&mut game, player);
        resolve_trigger(&mut game);
        settle(&mut game);
        for viewer in [player, player.other()] {
            let observation = game.observe(viewer);
            assert!(observation.library_piles.is_none());
            assert!(observation.zone_reveals.is_empty());
        }
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.state.players[player.index()].library.len(), before);
    }
}
