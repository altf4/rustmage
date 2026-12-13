use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const TRAVELER: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayIfSourceOnBattlefield { skip: 1 },
            Instruction::ExileSourceWithLandfallReturn(CounterKind::Voyage),
        ],
    }],
    ..CardRules::EMPTY
};
const LANDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(6969),
            amount: 2,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureWithCounter(
            CounterKind::PlusOne,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};
const COUNTER: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    ..CardRules::EMPTY
};

fn replay(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let mut indexed = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|candidate| *candidate == action)
        .unwrap();
    indexed
        .apply_index(game.actor().unwrap(), indexed.revision(), index)
        .unwrap();
    act(game, action.clone());
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
}

fn pair(game: &mut Game) {
    act(game, Action::Pass);
    replay(game, Action::Pass);
}

fn order(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

fn upkeep(game: &mut Game) {
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
}

fn exile_traveler(game: &mut Game) {
    upkeep(game);
    pair(game);
    replay(game, Action::ChooseOptional { accept: true });
}

fn lands(game: &mut Game, controller: Player) {
    if game.actor() != Some(controller) {
        act(game, Action::Pass);
    }
    let spell = put(game, controller, "Opt", Zone::Hand);
    cast(game, spell, None);
    pair(game);
    order(game);
}

#[test]
fn voyage_counters_are_public_and_returns_apply_entry_counters_before_drawing() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TRAVELER),
        (Card::from_name("Opt").unwrap(), &LANDS),
        (Card::from_name("Short Bow").unwrap(), &OBSERVER),
    ]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let traveler = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, p, "Short Bow", Zone::Battlefield);
        let mut declined = game.clone();
        upkeep(&mut declined);
        pair(&mut declined);
        replay(&mut declined, Action::ChooseOptional { accept: false });
        assert_eq!(declined.object_view(traveler).zone, Zone::Battlefield);
        assert!(declined.observe(p).exile_landfall_returns.is_none());
        exile_traveler(&mut game);
        let exiled = game.object_ref(traveler);
        for viewer in [p, p.other()] {
            let view = game.observe(viewer);
            let grants = view.exile_landfall_returns.unwrap();
            assert_eq!(grants.len(), 1);
            assert_eq!(grants[0].object, exiled);
            assert_eq!(grants[0].counter, CounterKind::Voyage);
        }
        lands(&mut game, p);
        assert_eq!(game.state.stack.len(), 2);
        assert_ne!(
            game.state.stack[0].entering_object,
            game.state.stack[1].entering_object
        );
        for count in 1..=2 {
            pair(&mut game);
            replay(&mut game, Action::ChooseOptional { accept: true });
            assert_eq!(game.counter_count(traveler, CounterKind::Voyage), count);
            assert_eq!(game.object_ref(traveler), exiled);
        }
        lands(&mut game, p);
        let library_before = game.state.players[p.index()].library.len();
        pair(&mut game);
        replay(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(
            game.state.players[p.index()].library.len(),
            library_before - 2
        );
        assert_eq!(game.object_view(traveler).zone, Zone::Battlefield);
        assert_eq!(game.counter_count(traveler, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(traveler, CounterKind::Voyage), 0);
        assert!(game.observe(p).exile_landfall_returns.is_none());
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].life, 21);
        assert_eq!(
            game.state.players[p.index()].library.len(),
            library_before - 2
        );
    }
}

#[test]
fn only_the_exiled_cards_owner_gets_land_triggers_and_a_zero_counter_return_is_legal() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TRAVELER),
        (Card::from_name("Opt").unwrap(), &LANDS),
    ]);
    let owner = Player::P0;
    let thief = owner.other();
    let mut game = scenario(thief);
    let traveler = put(&mut game, owner, "Grizzly Bears", Zone::Battlefield);
    let confiscate = put(&mut game, thief, "Confiscate", Zone::Hand);
    cast(&mut game, confiscate, Some(Target::Card(traveler)));
    settle(&mut game);
    assert_eq!(game.object_view(traveler).controller, thief);
    exile_traveler(&mut game);
    lands(&mut game, thief);
    assert!(game.state.stack.is_empty());
    lands(&mut game, owner);
    assert!(game.state.stack.iter().all(|item| item.controller == owner));
    let before = game.state.players[owner.index()].library.len();
    pair(&mut game);
    replay(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(game.state.players[owner.index()].library.len(), before);
    assert_eq!(game.object_view(traveler).controller, owner);
    assert_eq!(game.counter_count(traveler, CounterKind::PlusOne), 0);
}

#[test]
fn countering_one_land_trigger_and_reexiling_the_card_cannot_rebind_the_other() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &TRAVELER),
        (Card::from_name("Opt").unwrap(), &LANDS),
        (Card::from_name("Negate").unwrap(), &COUNTER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let traveler = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    exile_traveler(&mut game);
    lands(&mut game, p);
    let first = game.object_ref(traveler);
    let trigger = game.state.stack.last().unwrap().id;
    let counter = put(&mut game, p, "Negate", Zone::Hand);
    cast(&mut game, counter, Some(Target::Stack(trigger)));
    pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.counter_count(traveler, CounterKind::Voyage), 0);
    game.move_object(traveler, Zone::Battlefield);
    exile_traveler(&mut game);
    assert_ne!(game.object_ref(traveler), first);
    assert_eq!(game.state.stack.len(), 1);
    pair(&mut game);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.counter_count(traveler, CounterKind::Voyage), 0);
    assert_eq!(game.object_view(traveler).zone, Zone::Exile);
}
