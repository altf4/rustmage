//! Random returns choose an eligible graveyard card during resolution and
//! bind all later effects to its successful battlefield incarnation.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const KEYWORDS: Keywords = Keywords::FLYING
    .union(Keywords::TRAMPLE)
    .union(Keywords::HASTE);
const PAYMENT: Mana = [0, 0, 1, 0, 0, 2];
const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Black],
                ))],
                4,
            ),
            Instruction::CaptureEntryResult,
            Instruction::ReturnRandomGraveyardCreature {
                exile_on_exit: true,
            },
            Instruction::GrantEntryResultKeywords {
                keywords: KEYWORDS,
                permanent: true,
            },
            Instruction::ScheduleEntryResultExile { own_end_step: true },
        ],
    )],
    ..CardRules::EMPTY
};

fn offer(game: &mut Game) {
    let source = put(game, P, "Hill Giant", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());
    game.move_object(source, Zone::Exile);
    game.state.players[P.index()].mana = PAYMENT;
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(
        game.legal_actions()
            .contains(&Action::DeclineResolutionMana)
    );
}

fn commit() -> Action {
    Action::PayResolutionMana { payment: PAYMENT }
}

fn end(game: &mut Game, active: Player) {
    game.state.active = active;
    game.state.priority = active;
    game.begin_step(Step::End);
    game.prepare_triggers();
}

fn receipt(game: &Game, id: CardId) {
    let entrant = game.object_view(id);
    assert_eq!(entrant.zone, Zone::Battlefield);
    assert_eq!(entrant.controller, P);
    assert!(entrant.keywords.contains(KEYWORDS));
    assert!(entrant.exile_on_exit);
    let delayed = &game.state.delayed_returns.as_ref().unwrap()[0].view;
    assert!(delayed.own_end_step);
    assert_eq!(delayed.controller, P);
    assert!(delayed.returning.exile_after);
    assert_eq!(delayed.returning.object, entrant.reference);
}

#[test]
fn the_paid_trigger_samples_only_eligible_cards_and_branches_preserve_rng() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    let mut game = scenario(P);
    let first = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut game, Q, "Horned Turtle", Zone::Graveyard);
    let spell = put(&mut game, P, "Opt", Zone::Graveyard);
    let second = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let before = game.state.rng;
    offer(&mut game);
    assert_eq!(game.state.rng, before);
    reject(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(declined.state.rng, before);
    assert_eq!(declined.state.players[P.index()].mana, PAYMENT);
    assert!(declined.state.delayed_returns.is_none());
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == commit())
        .unwrap();
    for (seed, selected, left) in [(2, first, second), (0, second, first)] {
        let mut raw = game.clone();
        raw.state.rng.0 = seed;
        let saved = raw.snapshot();
        let mut indexed = raw.clone();
        act(&mut raw, commit());
        indexed.apply_index(P, indexed.revision(), index).unwrap();
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_ne!(raw.state.rng.0, seed);
        assert_eq!(raw.state.players[P.index()].mana, [0; 6]);
        receipt(&raw, selected);
        for id in [left, foreign, spell] {
            assert_eq!(raw.object_view(id).zone, Zone::Graveyard);
        }
        indexed.restore(&saved).unwrap();
        assert_eq!(indexed.state.rng.0, seed);
        act(&mut indexed, commit());
        assert_eq!(raw.snapshot(), indexed.snapshot());
    }
}

#[test]
fn empty_or_prohibited_returns_and_suspended_entry_do_not_grant_early_effects() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    let mut game = scenario(P);
    let mut empty = game.clone();
    let before = empty.state.rng;
    offer(&mut empty);
    act(&mut empty, commit());
    assert_eq!(empty.state.rng, before);
    assert_eq!(empty.state.players[P.index()].mana, [0; 6]);
    assert!(empty.state.delayed_returns.is_none());

    let body = put(&mut game, P, "Adaptive Automaton", Zone::Graveyard);
    let mut barred = game.clone();
    put(&mut barred, Q, "Soulless Jailer", Zone::Battlefield);
    offer(&mut barred);
    act(&mut barred, commit());
    assert_eq!(barred.object_view(body).zone, Zone::Graveyard);
    assert!(!barred.object_view(body).exile_on_exit);
    assert!(barred.state.delayed_returns.is_none());

    offer(&mut game);
    act(&mut game, commit());
    assert_eq!(game.object_view(body).zone, Zone::Graveyard);
    assert!(game.state.delayed_returns.is_none());
    assert!(!game.object_view(body).exile_on_exit);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseEntryValue { .. })
    });
    receipt(&game, body);
}

#[test]
fn control_changes_and_skipped_end_steps_keep_the_original_players_exile_trigger() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    let mut game = scenario(P);
    let body = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    offer(&mut game);
    act(&mut game, commit());
    receipt(&game, body);
    let entrant = game.object_ref(body);
    game.change_controller(entrant, Q);
    end(&mut game, Q);
    assert!(game.state.stack.is_empty());
    assert!(game.state.delayed_returns.is_some());
    game.finish_cleanup();
    assert!(game.keywords(body).contains(KEYWORDS));
    end(&mut game, P);
    assert_eq!(game.state.stack.len(), 1);
    let trigger = game.state.stack[0].id;
    assert_eq!(game.state.stack[0].kind, StackKind::DelayedReturn);
    assert_eq!(game.state.stack[0].controller, P);
    let mut countered = game.clone();
    settle(&mut game);
    assert_eq!(game.object_view(body).zone, Zone::Exile);

    countered.state.players[P.index()].mana = [8; 6];
    let counter = put(&mut countered, P, "Spider-Sense", Zone::Hand);
    cast(&mut countered, counter, Some(Target::Stack(trigger)));
    settle(&mut countered);
    end(&mut countered, P);
    assert!(countered.state.stack.is_empty());
    assert_eq!(countered.object_ref(body), entrant);
    assert!(countered.keywords(body).contains(KEYWORDS));
    for destination in [Zone::Hand, Zone::Library, Zone::Graveyard] {
        let mut branch = countered.clone();
        branch.move_object(body, destination);
        assert_eq!(branch.object_view(body).zone, Zone::Exile);
        assert!(!branch.object_view(body).exile_on_exit);
    }
}

#[test]
fn exile_and_return_escape_the_old_departure_replacement_and_delayed_trigger() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &WATCHER)]);
    let mut game = scenario(P);
    let body = put(&mut game, P, "Bear Cub", Zone::Graveyard);
    offer(&mut game);
    act(&mut game, commit());
    let entrant = game.object_ref(body);
    game.move_object(body, Zone::Exile);
    game.move_object(body, Zone::Battlefield);
    assert_ne!(game.object_ref(body), entrant);
    assert!(!game.keywords(body).contains(Keywords::HASTE));
    assert!(!game.object_view(body).exile_on_exit);
    end(&mut game, P);
    settle(&mut game);
    assert_eq!(game.object_view(body).zone, Zone::Battlefield);
    game.move_object(body, Zone::Hand);
    assert_eq!(game.object_view(body).zone, Zone::Hand);
}
