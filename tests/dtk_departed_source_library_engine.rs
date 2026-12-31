//! Untargeted library placement uses the exact graveyard arrival of a source.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const RETURN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may(1),
        Instruction::ChooseDepartedSourceLibraryPosition,
    ])],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn the_former_controller_can_decline_or_place_the_exact_card_in_its_owners_library() {
    let name = Card::from_name("Grizzly Bears").unwrap();
    let _rules = fixture_rules::activate(&[(name, &RETURN)]);
    for controller in [Player::P0, Player::P1] {
        let owner = controller.other();
        let mut game = scenario(controller);
        let card = spawn(&mut game, owner, name, Zone::Battlefield);
        let battlefield = game.object_ref(card);
        game.change_controller(battlefield, controller);
        let shock = put(&mut game, controller, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(card)));
        passes(&mut game);
        let arrival = game.object_ref(card);
        assert_ne!(arrival, battlefield);
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        let trigger = &game.state.stack[0];
        assert_eq!(trigger.controller, controller);
        assert!(trigger.targets.is_empty());
        assert_eq!(trigger.source_identity().unwrap().0, battlefield);
        let death = trigger.source_move.as_ref().unwrap();
        assert_eq!((death.before, death.after), (battlefield, arrival));

        let mut stale = game.clone();
        stale.move_object(card, Zone::Exile);
        stale.move_object(card, Zone::Graveyard);
        settle(&mut stale);
        assert_ne!(stale.object_ref(card), arrival);
        assert_eq!(stale.object_view(card).zone, Zone::Graveyard);

        passes(&mut game);
        assert_eq!(game.actor(), Some(controller));
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseOptional { accept: false });
        settle(&mut declined);
        assert_eq!(declined.object_view(card).zone, Zone::Graveyard);
        act(&mut game, Action::ChooseOptional { accept: true });
        let view = game.observe(controller).target_library.unwrap();
        assert_eq!(
            (view.source, view.target, view.player),
            (arrival, arrival, controller)
        );
        assert!(game.observe(owner).target_library.is_none());
        reject(
            &mut game,
            Action::ChooseLibraryDestination {
                object: battlefield,
                destination: LibraryDestination::Top,
            },
        );

        let checkpoint = game.snapshot();
        for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
            game.restore(&checkpoint).unwrap();
            let choose = Action::ChooseLibraryDestination {
                object: arrival,
                destination,
            };
            assert_eq!(game.apply(owner, choose.clone()), Err(Error::WrongActor));
            assert_eq!(game.snapshot(), checkpoint);
            let index = game
                .legal_actions()
                .iter()
                .position(|action| *action == choose)
                .unwrap();
            let mut indexed = game.clone();
            indexed
                .apply_index(controller, game.revision(), index)
                .unwrap();
            act(&mut game, choose);
            assert_eq!(game.snapshot(), indexed.snapshot());
            settle(&mut game);
            let library = &game.state.players[owner.index()].library;
            let on_top = destination == LibraryDestination::Top;
            assert_eq!(
                if on_top {
                    library.last()
                } else {
                    library.first()
                },
                Some(&card)
            );
            assert!(
                !game.state.players[controller.index()]
                    .library
                    .contains(&card)
            );
            assert_eq!(game.object_view(card).zone, Zone::Library);
            for viewer in [controller, owner] {
                let observed = game.observe(viewer);
                assert!(observed.last_target_library_move.is_none());
                assert_eq!(
                    observed.known_library_top[owner.index()].map(|top| top.card),
                    on_top.then_some(name)
                );
            }
        }
    }
}
