//! Declaration-time filters and exact recipients for Dreadhorde Invasion.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardRules, one},
    cards::*,
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const OBSERVER: &str = "Impact Tremors";
const ZOMBIE: Card = Card::from_catalogue_id(9298); // Zombie Berserker token
const INVASION: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksMatching {
            filter: CreatureFilter {
                relation: 0,
                other: false,
                subtype: Some("Zombie"),
                keyword: Keywords::NONE,
                attacking: false,
                tokens: Some(true),
                artifact: false,
            },
            power_min: 6,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Entering,
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};
const AMASS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Amass {
            player: PlayerSet::Controller,
            subtype: &["Zombie"],
            amount: AmountValue::Fixed(5),
            remember: false,
        }],
    ),
    ..CardRules::EMPTY
};
const CHANGE_TYPES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::ChangeCreatureTypesUntilEndTurn {
            subject: Subject::Targets,
            types: &["Bear"],
            additional: false,
        }],
    ),
    ..CardRules::EMPTY
};
const ATTACKING_ENTRANT: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackDeclared {
            minimum: 1,
            power_min: None,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateSizedAttackingToken {
            token: ZOMBIE,
            size: ResolvedStatValue::Fixed(6),
        }],
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin_attack(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

fn zombie(game: &mut Game, player: Player, counters: u64) -> CardId {
    let id = spawn(game, player, ZOMBIE, Zone::Battlefield);
    game.add_counter(id, CounterKind::PlusOne, counters);
    id
}

fn lifelink(game: &Game, card: CardId) -> bool {
    game.keywords(card).contains(Keywords::LIFELINK)
}

fn order_fork(game: &mut Game) {
    let before = game.snapshot();
    let actor = game.actor().unwrap();
    let actions = game.legal_actions();
    let (index, action) = actions
        .iter()
        .enumerate()
        .find(|(_, action)| matches!(action, Action::PutTrigger { .. }))
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
}

#[test]
fn only_declared_controlled_zombie_tokens_with_enough_signed_power_gain_exact_lifelink() {
    let _rules = fixture_rules::activate(&[
        (named(OBSERVER), &INVASION),
        (named("Opt"), &AMASS),
        (named("Giant Growth"), &CHANGE_TYPES),
    ]);
    let mut game = scenario(P);
    let source = put(&mut game, P, OBSERVER, Zone::Battlefield);
    let army = spawn(&mut game, P, Card::GoblinArmyToken, Zone::Battlefield);
    game.add_counter(army, CounterKind::PlusOne, 1);
    let spell = put(&mut game, P, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert!(game.has_subtype(army, "Zombie"));
    assert!(game.has_subtype(army, "Army"));
    assert_eq!(game.stats(army).power, 6);
    let full = zombie(&mut game, P, 4);
    let below = zombie(&mut game, P, 3);
    let negative = zombie(&mut game, P, 0);
    game.state.objects[negative as usize].growth.power = -7;
    assert_eq!(game.stats(negative).power, -5);
    let physical = put(&mut game, P, "Gravedigger", Zone::Battlefield);
    game.add_counter(physical, CounterKind::PlusOne, 6);
    let goblin = spawn(&mut game, P, Card::GoblinArmyToken, Zone::Battlefield);
    game.add_counter(goblin, CounterKind::PlusOne, 6);
    let walker = put(
        &mut game,
        Q,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 60);
    let defender = game.object_ref(walker);
    let [army_ref, full_ref] = [army, full].map(|id| game.object_ref(id));

    begin_attack(&mut game);
    act(&mut game, Action::Attack { card: full });
    for card in [army, below, negative, physical, goblin] {
        act(&mut game, Action::AttackPlaneswalker { card, defender });
    }
    act(&mut game, Action::FinishAttackers);
    assert!(matches!(
        game.state.pending,
        Pending::OrderTriggers { player: P }
    ));
    let mut records: Vec<_> = game
        .state
        .ordering_triggers
        .iter()
        .map(|packet| {
            assert_eq!(packet.source.unwrap().id, source);
            assert!(packet.targets.is_empty());
            assert_eq!(
                packet.entering_object,
                Some(packet.event_object.as_ref().unwrap().object)
            );
            packet.entering_object.unwrap()
        })
        .collect();
    records.sort_unstable();
    assert_eq!(records, [army_ref, full_ref]);

    let mut replacement = game.clone();
    replacement.move_object(full, Zone::Exile);
    replacement.state_based_actions();
    let [new]: [ObjectRef; 1] = replacement
        .create_token_batch_capture(P, ZOMBIE, 1, false, None, true)
        .try_into()
        .unwrap();
    assert_eq!(new.card, full);
    assert_ne!(new, full_ref);
    replacement.add_counter(new.card, CounterKind::PlusOne, 4);
    order_fork(&mut replacement);
    settle(&mut replacement);
    assert!(lifelink(&replacement, army));
    assert!(!lifelink(&replacement, new.card));

    order_fork(&mut game);
    let rewrite = put(&mut game, P, "Giant Growth", Zone::Hand);
    cast(&mut game, rewrite, Some(Target::Card(army)));
    pass_pair(&mut game);
    assert!(!game.has_subtype(army, "Zombie"));
    game.pay_counters(army, &Counters::of(CounterKind::PlusOne, 2));
    assert_eq!(game.stats(army).power, 4);
    settle(&mut game);
    assert!([army, full].into_iter().all(|card| lifelink(&game, card)));
    assert!(
        [below, negative, physical, goblin]
            .into_iter()
            .all(|card| !lifelink(&game, card))
    );

    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].life, 30);
    assert_eq!(game.state.players[Q.index()].life, 14);
    assert!(lifelink(&game, army));
    for step in [Step::EndCombat, Step::Main2, Step::End] {
        pass_pair(&mut game);
        assert_eq!(game.state.step, step);
    }
    pass_pair(&mut game);
    assert_eq!(game.state.active, Q);
    assert!([army, full].into_iter().all(|card| !lifelink(&game, card)));
}

#[test]
fn an_opposing_zombie_and_a_zombie_created_attacking_do_not_trigger_the_declaration_filter() {
    let _rules = fixture_rules::activate(&[
        (named(OBSERVER), &INVASION),
        (named("Bear Cub"), &ATTACKING_ENTRANT),
    ]);
    let mut opposing = scenario(Q);
    put(&mut opposing, P, OBSERVER, Zone::Battlefield);
    let attacker = zombie(&mut opposing, Q, 5);
    begin_attack(&mut opposing);
    act(&mut opposing, Action::Attack { card: attacker });
    act(&mut opposing, Action::FinishAttackers);
    assert!(opposing.state.stack.is_empty());
    assert!(!lifelink(&opposing, attacker));

    let mut created = scenario(P);
    put(&mut created, P, OBSERVER, Zone::Battlefield);
    let creator = put(&mut created, P, "Bear Cub", Zone::Battlefield);
    begin_attack(&mut created);
    act(&mut created, Action::Attack { card: creator });
    act(&mut created, Action::FinishAttackers);
    assert_eq!(created.state.stack.len(), 1);
    pass_pair(&mut created);
    if matches!(created.state.pending, Pending::Mobilize { .. }) {
        act(
            &mut created,
            Action::ChooseMobilizeDefender {
                defender: CombatDefender::Player(Q),
            },
        );
    }
    settle(&mut created);
    let token = created.controlled_token_ids(P).next().unwrap();
    let view = created.object_view(token);
    assert!(view.attacking && view.has_subtype("Zombie"));
    assert_eq!(view.power, 6);
    assert!(!lifelink(&created, token));
}
