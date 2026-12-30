//! Untargeted damage-dealer blink and exact turn-duration subscriptions.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const OPTIONAL_BLINK: &[Instruction] = &[
    Instruction::may_if(OptionalCondition::CombatDamageDealerOnBattlefield, 1),
    Instruction::BlinkCombatDamageDealer,
];

const DELAYED_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_CREATURE)),
            program: &[
                Instruction::cannot_be_blocked(Subject::Targets),
                Instruction::DelayTargetEvent {
                    event: DelayedTargetEvent::CombatDamage,
                    ability: 1,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: OPTIONAL_BLINK,
        },
    ],
    ..CardRules::EMPTY
};

const PLAYER_DAMAGE: TriggerCondition = TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER;

const PLAYER_DAMAGE_PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::When {
            guard: StepGuard::ClassLevelAtLeast(3),
            event: &PLAYER_DAMAGE,
        },
        targets: TargetPlan::NONE,
        program: OPTIONAL_BLINK,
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

fn place_triggers(game: &mut Game) {
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PutTrigger { .. }))
    {
        act(game, action);
    }
}

fn first_strike(game: &mut Game, attackers: &[CardId]) {
    for _ in 0..8 {
        if game.state.pending == Pending::Attackers {
            break;
        }
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Attackers);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    pass_pair(game);
    act(game, Action::FinishBlockers);
    pass_pair(game);
    assert_eq!(game.state.step, Step::FirstStrikeDamage);
}

fn schedule(game: &mut Game, player: Player, watched: CardId) -> CardId {
    let source = put(game, player, "Hill Giant", Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(watched),
        },
    );
    settle(game);
    source
}

#[test]
fn a_delayed_exact_watch_repeats_after_declining_and_returns_under_owner_control() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DELAYED_PROVIDER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let watched = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let original = game.object_ref(watched);
        game.change_controller(original, player);
        game.grant_keyword_effects(
            &[watched],
            original,
            Keywords::HASTE.union(Keywords::DOUBLE_STRIKE),
        );
        let source = schedule(&mut game, player, watched);
        assert!(game.keywords(watched).contains(Keywords::CANT_BE_BLOCKED));
        game.move_object(source, Zone::Graveyard);
        assert_eq!(
            game.observe(player).delayed_target_events.unwrap()[0].subject,
            original
        );

        first_strike(&mut game, &[watched]);
        place_triggers(&mut game);
        let trigger = game.state.stack.last().unwrap();
        assert!(trigger.targets.is_empty());
        assert_eq!(
            trigger.creature_combat_event.as_ref().unwrap().dealer,
            original
        );
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept: false });
        assert_eq!(game.object_ref(watched), original);

        pass_pair(&mut game);
        place_triggers(&mut game);
        assert_eq!(game.state.step, Step::CombatDamage);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.state.players[player.other().index()].life, 16);
        assert_ne!(game.object_ref(watched), original);
        assert_eq!(game.object_view(watched).controller, player.other());
        assert_eq!(
            game.observe(player).delayed_target_events.unwrap()[0].subject,
            original
        );
        game.finish_cleanup();
        assert!(game.observe(player).delayed_target_events.is_none());
    }
}

#[test]
fn one_dealer_to_multiple_recipients_yields_one_delayed_packet_and_never_rebinds() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DELAYED_PROVIDER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let watched = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let source = schedule(&mut game, player, watched);
    game.move_object(source, Zone::Graveyard);
    let original = game.object_ref(watched);
    game.change_controller(original, player.other());
    let event = DamageEvent {
        preventable: true,
        source: game.damage_source(watched),
        target: Target::Card(blocker),
        amount: 1,
        combat: true,
    };
    let mut newer = game.clone();
    newer.move_object(watched, Zone::Exile);
    newer.move_object(watched, Zone::Battlefield);
    newer.apply_damage_batch(&[DamageEvent {
        source: newer.damage_source(watched),
        ..event
    }]);
    newer.advance_replacements(false);
    assert!(newer.state.pending_triggers.is_empty() && newer.state.stack.is_empty());

    let mut noncombat = game.clone();
    noncombat.apply_damage_batch(&[DamageEvent {
        combat: false,
        ..event
    }]);
    noncombat.advance_replacements(false);
    assert!(noncombat.state.pending_triggers.is_empty() && noncombat.state.stack.is_empty());

    game.apply_damage_batch(&[
        event,
        DamageEvent {
            target: Target::Player(player),
            ..event
        },
    ]);
    game.advance_replacements(false);
    let packets: Vec<_> = game
        .state
        .pending_triggers
        .iter()
        .chain(game.state.stack.iter())
        .collect();
    assert_eq!(packets.len(), 1);
    assert_eq!(packets[0].controller, player);
    assert_eq!(
        packets[0].creature_combat_event.as_deref(),
        Some(&CreatureCombatEventView {
            dealer: original,
            amount: 2,
        })
    );
    assert!(packets[0].targets.is_empty());
}

#[test]
fn class_triggers_for_each_creature_that_hits_a_player_and_blink_ends_its_attack() {
    let class = named("Doubling Season");
    let _rules = fixture_rules::activate(&[(class, &PLAYER_DAMAGE_PROVIDER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, class, Zone::Battlefield);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[first as usize].gained_keywords = Keywords::DOUBLE_STRIKE;
    game.state.objects[second as usize].gained_keywords = Keywords::FIRST_STRIKE;
    let first_before = game.object_ref(first);
    let second_before = game.object_ref(second);

    let mut level_two = game.clone();
    level_two.state.objects[source as usize].class_level = 2;
    first_strike(&mut level_two, &[first, second]);
    assert!(level_two.state.stack.is_empty());
    assert!(level_two.state.pending_triggers.is_empty());

    game.state.objects[source as usize].class_level = 3;
    let mut permanent_hit = game.clone();
    let walker = put(
        &mut permanent_hit,
        player.other(),
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    permanent_hit.add_counter(walker, CounterKind::Loyalty, 3);
    permanent_hit.apply_damage_batch(&[DamageEvent {
        preventable: true,
        source: permanent_hit.damage_source(first),
        target: Target::Card(walker),
        amount: 1,
        combat: true,
    }]);
    permanent_hit.advance_replacements(false);
    assert!(
        permanent_hit.state.pending_triggers.is_empty() && permanent_hit.state.stack.is_empty()
    );

    first_strike(&mut game, &[first, second]);
    place_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    assert!(
        game.state
            .stack
            .iter()
            .all(|trigger| trigger.targets.is_empty())
    );
    game.move_object(source, Zone::Graveyard);
    for _ in 0..2 {
        let dealer = game
            .state
            .stack
            .last()
            .unwrap()
            .damage_event
            .unwrap()
            .dealer
            .unwrap();
        pass_pair(&mut game);
        let action = Action::ChooseOptional {
            accept: dealer == first_before,
        };
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
    }
    assert_ne!(game.object_ref(first), first_before);
    assert_eq!(game.object_ref(second), second_before);
    assert!(
        !game
            .state
            .attackers
            .iter()
            .any(|attack| attack.card == first)
    );
    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::CombatDamage);
    assert_eq!(game.state.players[player.other().index()].life, 16);
    assert!(game.state.stack.is_empty());
}

const FREE_HAND_EMBLEM: Card = Card::from_catalogue_id(17853);
const COMMAND_FREE_HAND_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::FreeHandCast],
    }],
    ..CardRules::EMPTY
};

const LOYALTY_WATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(2, TargetRule::CREATURE),
            &[Instruction::DelayTargetEvent {
                event: DelayedTargetEvent::CombatDamageUntilControllerNextTurn,
                ability: 0,
            }],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::draw(3),
                Instruction::CreateEmblem(FREE_HAND_EMBLEM),
            ],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedTargetEvent,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

fn activate_loyalty_watch(game: &mut Game, walker: CardId, ability: u16, targets: &[CardId]) {
    act(
        game,
        Action::AnnounceActivate {
            card: walker,
            ability,
            counter_payment: Counters::default(),
        },
    );
    for &id in targets {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    settle(game);
}

#[test]
fn a_loyalty_watch_draws_for_exact_opposing_dealers_until_its_controllers_next_actual_turn() {
    let walker = named("Dovin Baan");
    let _rules = fixture_rules::activate(&[(walker, &LOYALTY_WATCH)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, walker, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 4);
        let double = put(&mut game, opponent, "Fencing Ace", Zone::Battlefield);
        let normal = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let unrelated = put(&mut game, opponent, "Runeclaw Bear", Zone::Battlefield);
        activate_loyalty_watch(&mut game, source, 0, &[double, normal]);
        assert_eq!(
            game.object_view(source).counters.get(CounterKind::Loyalty),
            5
        );
        game.move_object(source, Zone::Graveyard);
        game.finish_cleanup();
        assert_eq!(game.state.active, opponent);
        first_strike(&mut game, &[double, normal, unrelated]);
        place_triggers(&mut game);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

        pass_pair(&mut game);
        place_triggers(&mut game);
        assert_eq!(game.state.step, Step::CombatDamage);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
        let watches = game.observe(player).delayed_target_events.unwrap();
        assert_eq!(watches.len(), 2);

        let before_next_turn = game.snapshot();
        game.state.turn_skips.get_or_insert_default()[player.index()] = 1;
        game.finish_cleanup();
        assert_eq!(game.state.active, opponent);
        assert_eq!(game.observe(player).delayed_target_events.unwrap(), watches);
        game.restore(&before_next_turn).unwrap();
        game.finish_cleanup();
        assert_eq!(game.state.active, player);
        assert!(game.observe(player).delayed_target_events.is_none());
    }
}

#[test]
fn a_created_command_emblem_supplies_actual_free_hand_casts_for_its_controller() {
    let walker = named("Dovin Baan");
    let _rules = fixture_rules::activate(&[
        (walker, &LOYALTY_WATCH),
        (FREE_HAND_EMBLEM, &COMMAND_FREE_HAND_RULES),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, walker, Zone::Battlefield);
        game.add_counter(source, CounterKind::Loyalty, 7);
        let hand_spell = put(&mut game, player, "Divination", Zone::Hand);
        let graveyard_spell = put(&mut game, player, "Divination", Zone::Graveyard);
        let opposite_spell = put(&mut game, player.other(), "Divination", Zone::Hand);
        game.state.players[player.index()].mana = [0; 6];
        game.state.players[player.other().index()].mana = [0; 6];
        activate_loyalty_watch(&mut game, source, 1, &[]);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
        assert!(game.observe(player).objects.iter().any(|object| {
            object.card == FREE_HAND_EMBLEM
                && object.zone == Zone::Command
                && object.controller == player
        }));
        let free_action = |card| Action::AnnounceFree {
            card,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        reject(&mut game, free_action(graveyard_spell));
        let mut opposite = game.clone();
        opposite.finish_cleanup();
        assert_eq!(opposite.state.active, player.other());
        reject(&mut opposite, free_action(opposite_spell));

        choose(
            &mut game,
            |action| matches!(action, Action::AnnounceFree { card, .. } if *card == hand_spell),
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(hand_spell).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 5);
    }
}
