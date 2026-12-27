//! One initial sweep and a separate turn-long registration for each resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const SWEEP: Instruction = Instruction::GrowCreatures {
    filter: CreatureFilter {
        relation: -1,
        other: true,
        subtype: None,
        keyword: Keywords::NONE,
        attacking: false,
        tokens: None,
        artifact: false,
    },
    power: -1,
    toughness: -1,
};
const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                SWEEP,
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::AnyCreatureDeath,
                    ability: 1,
                    once: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[SWEEP],
        },
    ],
    ..CardRules::EMPTY
};
const DEATH_MULTIPLIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledPermanentCreatureDeath,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn order_triggers(game: &mut Game) {
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PutTrigger { .. }))
    {
        act(game, action);
    }
}

fn resolve_chain(game: &mut Game) {
    for _ in 0..36 {
        order_triggers(game);
        if game.state.stack.is_empty() && game.state.resolving.is_none() {
            return;
        }
        pass_pair(game);
    }
    panic!("creature-death chain did not resolve");
}

fn enter_source(game: &mut Game) -> CardId {
    let source = put(game, P, "Grizzly Bears", Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    source
}

fn spell_on(game: &mut Game, name: &str, target: CardId) {
    let spell = put(game, P, name, Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    pass_pair(game);
}

fn registrations(game: &Game) -> Vec<ObjectRef> {
    game.observe(P)
        .turn_callbacks
        .unwrap_or_default()
        .into_iter()
        .filter(|callback| callback.event == TurnCallbackEvent::AnyCreatureDeath)
        .map(|callback| callback.item.source.unwrap().object)
        .collect()
}

#[test]
fn doubled_enters_triggers_register_independently_before_each_death_wave() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE)]);
    let mut game = scenario(P);
    let yarok = put(&mut game, P, "Yarok, the Desecrated", Zone::Battlefield);
    game.add_counter(yarok, CounterKind::PlusOne, 8);
    let own = put(&mut game, P, "Goblin Piker", Zone::Battlefield);
    let foreign = put(&mut game, Q, "Goblin Piker", Zone::Battlefield);
    let large = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let source = enter_source(&mut game);
    let current = game.object_ref(source);
    order_triggers(&mut game);
    assert!(registrations(&game).is_empty());
    assert_eq!(game.state.stack.len(), 2);

    pass_pair(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    assert_eq!(registrations(&game), [current]);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 3);
    resolve_chain(&mut game);
    assert_eq!(registrations(&game), [current, current]);
    assert_eq!(stats(&game, source), (4, 4));
    assert_eq!(stats(&game, large), (2, 2));

    let late = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    let witness = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    assert_eq!(stats(&game, witness), (6, 6));
    spell_on(&mut game, "Murder", late);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    assert_eq!(stats(&game, witness), (5, 5));
    resolve_chain(&mut game);
    assert_eq!(game.object_view(large).zone, Zone::Graveyard);
    assert_eq!(stats(&game, witness), (2, 2));
}

#[test]
fn a_returned_incarnation_is_excluded_only_by_its_own_registration() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE)]);
    let mut game = scenario(P);
    let large = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let source = enter_source(&mut game);
    let old = game.object_ref(source);
    resolve_chain(&mut game);
    spell_on(&mut game, "Flicker of Fate", source);
    resolve_chain(&mut game);
    let new = game.object_ref(source);
    assert_ne!(old, new);
    assert_eq!(registrations(&game), [old, new]);
    assert_eq!(stats(&game, source), (4, 4));
    assert_eq!(stats(&game, large), (4, 4));

    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    spell_on(&mut game, "Murder", victim);
    order_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    resolve_chain(&mut game);
    assert_eq!(stats(&game, source), (3, 3));
    assert_eq!(stats(&game, large), (2, 2));
}

#[test]
fn leaving_before_the_enters_trigger_resolves_does_not_stop_later_death_triggers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE)]);
    let mut game = scenario(P);
    let large = put(&mut game, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let source = enter_source(&mut game);
    let old = game.object_ref(source);
    spell_on(&mut game, "Murder", source);
    assert!(registrations(&game).is_empty());
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    resolve_chain(&mut game);
    assert_eq!(registrations(&game), [old]);
    assert_eq!(stats(&game, large), (5, 5));

    let victim = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    spell_on(&mut game, "Murder", victim);
    resolve_chain(&mut game);
    assert_eq!(stats(&game, large), (4, 4));
    assert_eq!(registrations(&game), [old]);
}

#[test]
fn suppression_and_exile_skip_delayed_triggers_while_death_multipliers_leave_them_single() {
    let provider = Card::from_name("Doubling Season").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &SOURCE), (provider, &DEATH_MULTIPLIER)]);
    let mut game = scenario(P);
    let large = put(&mut game, P, "Colossal Dreadmaw", Zone::Battlefield);
    let mut suppressed_entry = game.clone();
    put(&mut suppressed_entry, Q, "Hushbringer", Zone::Battlefield);
    enter_source(&mut suppressed_entry);
    assert!(suppressed_entry.state.stack.is_empty());
    assert!(registrations(&suppressed_entry).is_empty());
    assert_eq!(stats(&suppressed_entry, large), (6, 6));

    let source = enter_source(&mut game);
    resolve_chain(&mut game);
    let hush = put(&mut game, Q, "Hushbringer", Zone::Battlefield);
    let suppressed = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    spell_on(&mut game, "Murder", suppressed);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(suppressed).zone, Zone::Graveyard);
    spell_on(&mut game, "Murder", hush);
    assert!(game.state.stack.is_empty());
    assert_eq!(stats(&game, large), (5, 5));

    spawn(&mut game, P, provider, Zone::Battlefield);
    let ordinary = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    spell_on(&mut game, "Murder", ordinary);
    assert_eq!(game.state.stack.len(), 1);
    resolve_chain(&mut game);
    assert_eq!(stats(&game, large), (4, 4));

    put(&mut game, P, "Leyline of the Void", Zone::Battlefield);
    let exiled = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
    spell_on(&mut game, "Murder", exiled);
    assert!(game.state.stack.is_empty());
    assert_eq!(game.object_view(exiled).zone, Zone::Exile);
    assert_eq!(stats(&game, large), (4, 4));
    assert_eq!(registrations(&game), [game.object_ref(source)]);

    game.state.step = Step::Cleanup;
    game.finish_cleanup();
    assert!(registrations(&game).is_empty());
    game.move_object(source, Zone::Graveyard);
    assert!(game.state.pending_triggers.is_empty());
    assert_eq!(stats(&game, large), (6, 6));
}
