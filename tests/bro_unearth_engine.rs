//! Unearth is an exact graveyard activation, an independent departure replacement,
//! and a single counterable trigger at the next end step (CR 702.84).
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const UNEARTH: ActivatedAbility = ActivatedAbility::unearth(ManaCost {
    generic: 1,
    colored: [0, 0, 1, 0, 0, 0],
});
const GIANT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[UNEARTH],
    ..CardRules::EMPTY
};

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn activate_and_pay(game: &mut Game, source: CardId) {
    act(game, activation(source));
    pay(game);
}

fn returned(player: Player) -> (Game, CardId) {
    let mut game = scenario(player);
    let card = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    activate_and_pay(&mut game, card);
    settle(&mut game);
    let view = game.object_view(card);
    assert_eq!(view.zone, Zone::Battlefield);
    assert!(view.summoning_sick && view.keywords.contains(Keywords::HASTE));
    assert!(view.exile_on_exit);
    (game, card)
}

fn enter_end_step(game: &mut Game) {
    game.state.step = Step::Main2;
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert_eq!(game.state.step, Step::End);
}

#[test]
fn only_a_paid_sorcery_speed_activation_returns_the_exact_graveyard_source() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GIANT)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let in_hand = put(&mut game, player, "Hill Giant", Zone::Hand);
    let opponents = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    reject(&mut game, activation(in_hand));
    reject(&mut game, activation(opponents));

    game.state.step = Step::BeginCombat;
    reject(&mut game, activation(source));
    game.state.step = Step::Main1;
    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, activation(source));
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 1];
    activate_and_pay(&mut game, source);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);

    let mut stale = game.clone();
    stale.move_object(source, Zone::Exile);
    stale.move_object(source, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(source).zone, Zone::Graveyard);
    assert!(stale.state.delayed_returns.is_none());

    settle(&mut game);
    assert!(game.object_view(source).exile_on_exit);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    // If the activating player's end step was skipped, the next actual end
    // step still triggers, irrespective of the new active player.
    game.state.active = player.other();
    game.state.priority = player.other();
    enter_end_step(&mut game);
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.controller, player);
    assert_eq!(trigger.kind, StackKind::DelayedReturn);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert!(!game.object_view(source).exile_on_exit);
}

#[test]
fn countering_the_trigger_or_removing_abilities_does_not_cancel_the_replacement() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GIANT)]);
    let player = Player::P0;
    let (mut game, source) = returned(player);
    let entrant = game.object_ref(source);
    game.remove_abilities_exact(&[entrant], entrant, player, AnimationDuration::Permanent);
    assert!(!game.object_view(source).keywords.contains(Keywords::HASTE));
    enter_end_step(&mut game);
    let trigger = game.state.stack.last().unwrap().id;
    let counter = put(&mut game, player, "Spider-Sense", Zone::Hand);
    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, counter, Some(Target::Stack(trigger)));
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert!(game.object_view(source).exile_on_exit);
    enter_end_step(&mut game);
    assert!(game.state.stack.is_empty());

    for destination in [Zone::Hand, Zone::Graveyard, Zone::Library] {
        let mut branch = game.clone();
        branch.move_object(source, destination);
        assert_eq!(branch.object_view(source).zone, Zone::Exile);
        assert!(!branch.object_view(source).exile_on_exit);
    }
}

#[test]
fn genuine_blink_escapes_unearth_while_phasing_keeps_the_departure_replacement() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GIANT)]);
    let player = Player::P1;
    let (mut game, source) = returned(player);
    let entrant = game.object_ref(source);

    let mut phased = game.clone();
    phased.phase_out_batch(&[source]);
    enter_end_step(&mut phased);
    settle(&mut phased);
    assert!(phased.object_view(source).phased_out);
    phased.phase_in_for_untap(player);
    assert_eq!(phased.object_ref(source), entrant);
    assert!(phased.object_view(source).exile_on_exit);
    phased.move_object(source, Zone::Hand);
    assert_eq!(phased.object_view(source).zone, Zone::Exile);

    let portal = put(&mut game, player, "Splash Portal", Zone::Hand);
    cast(&mut game, portal, Some(Target::Card(source)));
    let saved = game.snapshot();
    let revision = game.revision();
    let actor = game.actor().unwrap();
    let pass = game
        .legal_actions()
        .iter()
        .position(|a| a == &Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, pass).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    drop(game);
    indexed.restore(&saved).unwrap();
    settle(&mut indexed);
    assert_ne!(indexed.object_ref(source), entrant);
    assert_eq!(indexed.object_view(source).zone, Zone::Battlefield);
    assert!(!indexed.object_view(source).exile_on_exit);
    assert!(
        !indexed
            .object_view(source)
            .keywords
            .contains(Keywords::HASTE)
    );
    enter_end_step(&mut indexed);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(source).zone, Zone::Battlefield);
    indexed.move_object(source, Zone::Graveyard);
    assert_eq!(indexed.object_view(source).zone, Zone::Graveyard);
}

const PAIR: MeldPair = MeldPair {
    source: Card::GrizzlyBears,
    partner: Card::HillGiant,
    combined: Card::from_catalogue_id(3344),
};
const MELDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::Meld(PAIR)],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_partner_returned_with_unearth_can_be_exiled_to_meld() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &GIANT), (PAIR.source, &MELDER)]);
    let player = Player::P0;
    let (mut game, partner) = returned(player);
    let source = spawn(&mut game, player, PAIR.source, Zone::Battlefield);
    act(&mut game, activation(source));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let object = game.object_ref(partner);
    act(&mut game, Action::ChooseEffectObject { object });
    settle(&mut game);
    assert_eq!(game.object_view(source).card, PAIR.combined);
    assert_eq!(game.object_view(partner).zone, Zone::Outside);
    enter_end_step(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(source).card, PAIR.combined);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}

const DESK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        UNEARTH,
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            sorcery: false,
            exhaust: false,
            guard: ActivationGuard::Always,
            cycling: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn an_unearthed_noncreature_can_be_sacrificed_for_cost_but_a_blocked_entry_has_no_followup() {
    let prism = Card::from_name("Prophetic Prism").unwrap();
    let _rules = fixture_rules::activate(&[(prism, &DESK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let desk = spawn(&mut game, player, prism, Zone::Graveyard);
    activate_and_pay(&mut game, desk);
    let mut barred = game.clone();
    put(
        &mut barred,
        player.other(),
        "Soulless Jailer",
        Zone::Battlefield,
    );
    settle(&mut barred);
    assert_eq!(barred.object_view(desk).zone, Zone::Graveyard);
    assert!(!barred.object_view(desk).exile_on_exit);
    assert!(barred.state.delayed_returns.is_none());

    settle(&mut game);
    assert_eq!(game.object_view(desk).kinds, 16);
    assert!(game.object_view(desk).exile_on_exit);
    choose(
        &mut game,
        |action| matches!(action, Action::AnnounceActivate {card, ability: 1, ..} if *card == desk),
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(desk).zone, Zone::Exile);
    assert!(!game.object_view(desk).exile_on_exit);
    let initial_hand = game.hand_count(player);
    settle(&mut game);
    assert_eq!(game.hand_count(player), initial_hand + 1);
}
