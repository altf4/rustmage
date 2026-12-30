//! Delayed graveyard returns follow each entry's origin and the observer's exact incarnation.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::CreatureEntersFromOrCastFromYourGraveyard,
            },
            &[Instruction::schedule_next(TriggerStep::End, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        ),
    ],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_end(game: &mut Game) {
    game.begin_step(Step::End);
    game.prepare_triggers();
}

#[test]
fn stolen_entry_observes_the_graveyard_owner_and_returns_only_that_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let observer = spawn(
            &mut game,
            player.other(),
            Card::GrizzlyBears,
            Zone::Graveyard,
        );
        let other = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
        let exact = game.object_ref(observer);
        let bear = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
        let command = put(&mut game, player, "Command the Dreadhorde", Zone::Hand);
        announce(&mut game, command, &[Target::Card(bear)]);
        pass_pair(&mut game);
        assert_eq!(game.object_view(bear).controller, player);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].source.unwrap().object, exact);
        assert_eq!(game.state.stack[0].controller, player.other());
        pass_pair(&mut game);
        assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
        start_end(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        let mut stale = game.clone();
        stale.move_object(observer, Zone::Exile);
        stale.move_object(observer, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(observer).zone, Zone::Graveyard);
        settle(&mut game);
        let returned = game.object_view(observer);
        assert_eq!(returned.zone, Zone::Battlefield);
        assert!(returned.tapped);
        assert_eq!(returned.controller, player.other());
        assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    }
}

#[test]
fn simultaneous_creature_entries_create_separate_graveyard_triggers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    let entrants =
        ["Bear Cub", "Hill Giant"].map(|name| put(&mut game, player, name, Zone::Graveyard));
    let command = put(&mut game, player, "Command the Dreadhorde", Zone::Hand);
    announce(&mut game, command, &entrants.map(Target::Card));
    pass_pair(&mut game);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    start_end(&mut game);
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    pass_pair(&mut game);
    let returned = game.object_ref(observer);
    assert!(game.object_view(observer).tapped);
    settle(&mut game);
    assert_eq!(game.object_ref(observer), returned);
}

#[test]
fn graveyard_cast_needs_the_original_spell_to_enter_and_the_observer_present_then() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let observer = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    let giant = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    game.grant_graveyard_permission(player, game.object_ref(giant), GraveyardCastKind::Cast);
    cast(&mut game, giant, None);
    assert_eq!(game.state.stack.len(), 1);
    let spell = game.state.stack.last().unwrap().clone();
    assert_eq!(spell.cast.unwrap().origin, Zone::Graveyard);

    let mut countered = game.clone();
    let cancel = put(&mut countered, player.other(), "Cancel", Zone::Hand);
    act(&mut countered, Action::Pass);
    cast(&mut countered, cancel, Some(Target::Spell(giant)));
    settle(&mut countered);
    countered.move_object(giant, Zone::Exile);
    countered.grant_exile_play_permission(player, countered.object_ref(giant), false);
    act(&mut countered, Action::AnnounceExile { card: giant });
    pay(&mut countered);
    settle(&mut countered);
    start_end(&mut countered);
    assert!(countered.state.stack.is_empty());

    let mut late = game.clone();
    late.move_object(observer, Zone::Hand);
    pass_pair(&mut late);
    late.move_object(observer, Zone::Graveyard);
    start_end(&mut late);
    assert!(late.state.stack.is_empty());

    let mut suppressed = game.clone();
    put(
        &mut suppressed,
        player.other(),
        "Torpor Orb",
        Zone::Battlefield,
    );
    settle(&mut suppressed);
    start_end(&mut suppressed);
    assert!(suppressed.state.stack.is_empty());

    let copy = game.allocate_spell_copy(&spell, player);
    game.state.stack.push(copy);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].id, spell.id);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].source.unwrap().id, observer);
    game.move_object(giant, Zone::Exile);
    act(&mut game, Action::Pass);
    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    start_end(&mut game);
    settle(&mut game);
    assert!(game.object_view(observer).tapped);
    assert_eq!(game.object_view(observer).zone, Zone::Battlefield);
}

#[test]
fn an_opponent_casting_your_creature_from_your_graveyard_qualifies_for_neither_player() {
    const BORROW: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
                CREATURE_KIND,
                TargetRelation::Any,
            ))),
            &[Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: false,
                exile_on_graveyard: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER), (opt, &BORROW)]);
    let player = Player::P0;
    let mut game = scenario(player);
    for owner in [player, player.other()] {
        spawn(&mut game, owner, Card::GrizzlyBears, Zone::Graveyard);
    }
    let giant = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    let spell = spawn(&mut game, player, opt, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(giant)));
    pass_pair(&mut game);
    let object = game.object_ref(giant);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    act(&mut game, Action::FinishResolutionCasts);
    pass_pair(&mut game);
    assert_eq!(game.object_view(giant).controller, player);
    assert_eq!(game.object_view(giant).owner, player.other());
    assert!(game.state.stack.is_empty());
    start_end(&mut game);
    assert!(game.state.stack.is_empty());
}

#[test]
fn an_end_step_arrival_waits_until_the_next_end_and_checks_the_exact_source() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let observer = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
    let creature = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let land = put(&mut game, player, "Forest", Zone::Graveyard);
    start_end(&mut game);
    game.move_object(land, Zone::Battlefield);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.move_object(creature, Zone::Battlefield);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut replaced = game.clone();
    replaced.move_object(observer, Zone::Exile);
    replaced.move_object(observer, Zone::Graveyard);
    for branch in [&mut game, &mut replaced] {
        settle(branch);
        assert_eq!(branch.object_view(observer).zone, Zone::Graveyard);
        branch.finish_cleanup();
        assert_eq!(branch.state.active, player.other());
        start_end(branch);
        settle(branch);
    }
    assert_eq!(replaced.object_view(observer).zone, Zone::Graveyard);
    assert_eq!(game.object_view(observer).zone, Zone::Battlefield);
    assert!(game.object_view(observer).tapped);
}
