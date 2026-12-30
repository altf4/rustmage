//! Actual damage batches and exact graveyard results used by MKM triggers.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CLUE: Card = Card::from_catalogue_id(5296);
const RED: Mana = [0, 0, 0, 1, 0, 0];
const GRAVEYARD_SPELL_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledInstantSorceryDamagesOpponentOrBattle,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_pay(
                &[ResolutionCost::mana(ManaCost {
                    colored: RED,
                    generic: 0,
                })],
                3,
            ),
            Instruction::CaptureEntryResult,
            Instruction::ReturnSource(ReturnSpec::OWNER),
            Instruction::GrantEntryResultKeywords {
                keywords: Keywords::HASTE,
                permanent: false,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::CREATURES,
            predicates: &[],
            effect: BattlefieldGroupEffect::Damage {
                amount: AmountValue::Fixed(2),
                players: GroupDamagePlayers::BeforePermanents(PlayerSet::Each),
                target_amount: 0,
                exile_if_dies: None,
            },
        }],
    ),
    ..CardRules::EMPTY
};
const FORK: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const DAMAGE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamagedAtLeast(3),
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(CLUE, 1)],
    }],
    ..CardRules::EMPTY
};

const PER_SOURCE_DAMAGE_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamagedBySource,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileRandomHandCardRemember(PlayerSet::EventPlayer),
            Instruction::MayDeployRememberedExileLandOrCastFree,
        ],
    }],
    ..CardRules::EMPTY
};

const WITHER_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
            CreatureFilter::YOURS,
            Keywords::WITHER,
        ))],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDiesWithMaximumToughness {
            relation: CastRelation::Opponent,
            maximum: 0,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};

const ZERO_POWER: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    ..CardRules::EMPTY
};

const DEATH_OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            counters: DepartureCounters::Kind(CounterKind::Impostor),
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::OtherThanEventObject {
                base: &TargetRule::in_your_graveyard(1),
                excluded: None,
            },
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::ExileGraveyardArrival {
                from: TriggerObject::Event,
                result: ArrivalExile::Only,
            },
            Instruction::return_targets(ReturnSpec::OWNER),
        ],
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

#[test]
fn graveyard_spell_damage_observes_only_its_controllers_opponents_and_battles() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVEYARD_SPELL_DAMAGE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let graveyard = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let opposing_graveyard = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    let walker = put(
        &mut game,
        p.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let battle = put(&mut game, p, "@fixture/siege-front", Zone::Battlefield);
    game.add_counter(battle, CounterKind::Defense, 6);
    game.set_battle_protector(game.object_ref(battle), p.other());

    for (target, triggers) in [
        (Target::Player(p), false),
        (Target::Card(walker), false),
        (Target::Player(p.other()), true),
        (Target::Card(battle), true),
    ] {
        let mut branch = game.clone();
        let shock = put(&mut branch, p, "Shock", Zone::Hand);
        cast(&mut branch, shock, Some(target));
        pass_pair(&mut branch);
        assert_eq!(branch.state.stack.len(), usize::from(triggers));
        if triggers {
            let trigger = branch.state.stack.last().unwrap();
            assert_eq!(
                trigger.source().unwrap().object,
                branch.object_ref(graveyard)
            );
            pass_pair(&mut branch);
            act(&mut branch, Action::PayResolutionMana { payment: RED });
            settle(&mut branch);
            assert!(branch.on_battlefield(graveyard));
            assert!(branch.keywords(graveyard).contains(Keywords::HASTE));
        }
        assert_eq!(branch.object_view(opposing_graveyard).zone, Zone::Graveyard);
    }
}

#[test]
fn copied_spell_damage_triggers_but_simultaneous_death_does_not_register_in_time() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &GRAVEYARD_SPELL_DAMAGE),
        (named("Opt"), &SWEEP),
        (named("Negate"), &FORK),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let observer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let sweep = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, sweep, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
    assert!(game.state.stack.is_empty());

    let shock = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(p.other())));
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    let fork = put(&mut game, p, "Negate", Zone::Hand);
    cast(&mut game, fork, Some(Target::Spell(shock)));
    pass_pair(&mut game);
    assert!(game.state.stack.last().unwrap().is_copy);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(
        game.state.stack.last().unwrap().source().unwrap().id,
        observer
    );
}

fn kill(game: &mut Game, player: Player, victim: CardId) {
    let murder = put(game, player, "Murder", Zone::Hand);
    cast(game, murder, Some(Target::Card(victim)));
    pass_pair(game);
}

fn damage(game: &mut Game, events: &[DamageEvent]) {
    game.apply_damage_batch(events);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
}

#[test]
fn opposing_damage_triggers_per_dealer_and_recipient_with_frozen_payment_actor() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::OpposingSourceDamagesYouOrControlledPermanent,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayCosts {
                    payer: PlayerSet::EventPlayer,
                    costs: &[ResolutionCost::mana(ManaCost {
                        colored: [0; 6],
                        generic: 1,
                    })],
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(1)),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(named("Impact Tremors"), &OBSERVER)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let borrowed = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let battle = put(&mut game, player, "@fixture/siege-front", Zone::Battlefield);
    let ally_ref = game.object_ref(ally);
    let second_ref = game.object_ref(second);
    let battle_ref = game.object_ref(battle);
    let borrowed_ref = game.object_ref(borrowed);
    game.change_controller(borrowed_ref, opponent);
    game.set_battle_protector(battle_ref, opponent);
    game.add_counter(battle, CounterKind::Defense, 4);
    let protected = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    game.state.objects[protected as usize].gained_keywords = Keywords::PROTECTION_EVERYTHING;
    let hits = [
        (borrowed, Target::Player(player), 1, false),
        (borrowed, Target::Player(player), 2, false),
        (borrowed, Target::Card(ally), 2, false),
        (borrowed, Target::Card(battle), 1, false),
        (borrowed, Target::Card(protected), 1, false),
        (borrowed, Target::Player(opponent), 1, false),
        (second, Target::Card(ally), 1, true),
        (ally, Target::Card(second), 2, true),
    ]
    .map(|(source, target, amount, combat)| DamageEvent {
        source: game.damage_source(source),
        target,
        amount,
        preventable: true,
        combat,
    });
    damage(&mut game, &hits);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    assert_eq!(game.object_view(protected).damage, 0);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 3);
    assert_eq!(game.state.ordering_triggers.len(), 4);
    let mut rows = Vec::new();
    for packet in &game.state.ordering_triggers {
        assert_eq!(packet.controller, player);
        assert_eq!(packet.event_player, Some(opponent));
        let event = packet.event_object.as_ref().unwrap();
        let EventObjectFacts::DamageActorAtEvent(dealer) = event.facts else {
            panic!("expected a frozen damaging source");
        };
        assert_eq!(dealer.controller, opponent);
        if let Some(receipt) = &packet.damage_received {
            rows.push((dealer.reference, Some(receipt.recipient), receipt.amount));
        } else {
            let receipt = packet.damage_event.unwrap();
            assert_eq!(receipt.player, player);
            rows.push((dealer.reference, None, receipt.amount));
        }
    }
    rows.sort_unstable();
    assert_eq!(
        rows,
        [
            (borrowed_ref, None, 3),
            (borrowed_ref, Some(ally_ref), 2),
            (borrowed_ref, Some(battle_ref), 1),
            (second_ref, Some(ally_ref), 1),
        ]
    );

    game.change_controller(borrowed_ref, player);
    while !game.state.ordering_triggers.is_empty() {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    for number in 0..4 {
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(opponent));
        if number == 0 {
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
    }
    assert_eq!(game.state.players[player.index()].life, 17);
    assert_eq!(game.state.players[opponent.index()].life, 16);
}

#[test]
fn simultaneous_actual_damage_can_trigger_before_its_recipient_dies() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &DAMAGE_OBSERVER)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let red = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let more_red = put(&mut game, other, "Goblin Piker", Zone::Battlefield);
    let hit = |id| DamageEvent {
        source: game.damage_source(id),
        target: Target::Card(observer),
        amount: 2,
        combat: false,
        preventable: true,
    };
    let events = [hit(red), hit(more_red)];
    let mut split = game.clone();
    damage(&mut split, &events[..1]);
    assert!(split.state.stack.is_empty());
    damage(&mut split, &events[1..]);
    assert_eq!(split.object_view(observer).zone, Zone::Graveyard);
    assert!(split.state.stack.is_empty());

    let mut prevented = game.clone();
    prevented.state.objects[observer as usize].gained_keywords = Keywords::PROTECTION_RED;
    damage(&mut prevented, &events);
    assert!(prevented.on_battlefield(observer));
    assert!(prevented.state.stack.is_empty());

    damage(&mut game, &events);
    assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].damage_received.as_ref().unwrap().amount,
        4
    );
    settle(&mut game);
    assert_eq!(
        game.controlled_token_ids(player)
            .filter(|&id| game.object_view(id).card == CLUE)
            .count(),
        1,
    );
}

#[test]
fn each_actual_damage_source_uses_its_frozen_controller_and_an_exact_exile_result() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &PER_SOURCE_DAMAGE_OBSERVER)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(other);
    let observer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.state.objects[first as usize].controller = other;
    let second = put(&mut game, other, "Goblin Piker", Zone::Battlefield);
    let friendly = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let zero = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let prevented = put(&mut game, other, "Savannah Lions", Zone::Battlefield);
    game.state.objects[observer as usize].gained_keywords = Keywords::PROTECTION_WHITE;
    let exact_recipient = game.object_ref(observer);
    let land = put(&mut game, other, "Island", Zone::Hand);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let other_exile = put(&mut game, player, "Divination", Zone::Exile);
    game.state.land_played = true;
    game.state.players[player.index()].mana = [0; 6];
    let hit = |id, amount| DamageEvent {
        source: game.damage_source(id),
        target: Target::Card(observer),
        amount,
        combat: false,
        preventable: true,
    };
    let first_hit = hit(first, 1);
    let events = [
        first_hit,
        hit(second, 1),
        hit(first, 2),
        hit(friendly, 1),
        hit(zero, 0),
        hit(prevented, 3),
    ];
    game.apply_damage_batch(&events);
    assert!(!game.advance_replacements(false));
    game.state.objects[first as usize].controller = player;
    game.move_object(first, Zone::Graveyard);
    game.state_based_actions();
    game.prepare_triggers();
    assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
    assert_eq!(game.state.ordering_triggers.len(), 3);
    let find_trigger = |dealer, triggering_player, amount| {
        let exact_dealer = events
            .iter()
            .find(|event| event.source.object == dealer)
            .unwrap()
            .source;
        let trigger = game
            .state
            .ordering_triggers
            .iter()
            .find(|trigger| trigger.event_object.as_ref().unwrap().object == exact_dealer.reference)
            .unwrap();
        assert_eq!(trigger.event_player, Some(triggering_player));
        let facts = &trigger.event_object.as_ref().unwrap().facts;
        assert_eq!(*facts, EventObjectFacts::DamageActorAtEvent(exact_dealer));
        let damage = trigger.damage_received.as_ref().unwrap();
        assert_eq!((damage.recipient, damage.amount), (exact_recipient, amount));
        trigger.id
    };
    let first_trigger = find_trigger(first, other, 3);
    let second_trigger = find_trigger(second, other, 1);
    let friendly_trigger = find_trigger(friendly, player, 1);
    act(&mut game, Action::PutTrigger { id: second_trigger });
    act(
        &mut game,
        Action::PutTrigger {
            id: friendly_trigger,
        },
    );
    assert_eq!(game.state.stack.last().unwrap().id, first_trigger);
    pass_pair(&mut game);

    assert_eq!(game.actor(), Some(player));
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    let saved = game.snapshot();
    let put_land = Action::ChooseOptional { accept: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == put_land)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, put_land);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(land).controller, player);
    assert_eq!(game.object_view(land).owner, other);
    assert!(game.state.land_played);
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::ChooseOptional { accept: false });
    assert_eq!(indexed.object_view(land).zone, Zone::Exile);
    assert_eq!(game.state.active, other);

    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(player));
    let unrelated = game.object_ref(other_exile);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: unrelated,
            face: CastFace::Normal,
        },
    );
    let exiled = game.object_ref(spell);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: exiled,
            face: CastFace::Normal,
        },
    );
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (
            receipt.caster,
            receipt.origin,
            receipt.method,
            receipt.payment
        ),
        (player, Zone::Exile, CastMethod::Free, [0; 6])
    );
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other_exile).zone, Zone::Exile);
}

#[test]
fn random_hand_exile_replays_the_selected_card_without_showing_the_rest_of_the_hand() {
    let _rules = fixture_rules::activate(&[(named("Bear Cub"), &PER_SOURCE_DAMAGE_OBSERVER)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let dealer = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    let hand = [
        put(&mut game, other, "Divination", Zone::Hand),
        put(&mut game, other, "Opt", Zone::Hand),
    ];
    let hit = DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(observer),
        amount: 1,
        combat: false,
        preventable: true,
    };
    damage(&mut game, &[hit]);
    for card in hand {
        assert!(
            !game
                .observe(player)
                .objects
                .iter()
                .any(|object| object.id == card)
        );
    }
    act(&mut game, Action::Pass);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(other, game.revision(), index).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let [selected] = hand
        .iter()
        .copied()
        .filter(|&card| game.object_view(card).zone == Zone::Exile)
        .collect::<Vec<_>>()[..]
    else {
        panic!("exactly one hand card must be exiled");
    };
    let hidden = hand.into_iter().find(|&card| card != selected).unwrap();
    let observation = game.observe(player);
    assert!(
        observation
            .objects
            .iter()
            .any(|object| object.id == selected)
    );
    assert!(!observation.objects.iter().any(|object| object.id == hidden));
    let cast_selected = Action::CastExiledDuringResolution {
        object: game.object_ref(selected),
        face: CastFace::Normal,
    };
    assert!(game.legal_actions().contains(&cast_selected));
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(selected).zone, Zone::Exile);
    assert_eq!(decline.object_view(hidden).zone, Zone::Hand);

    act(&mut game, cast_selected);
    pay(&mut game);
    let receipt = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!((receipt.caster, receipt.method), (player, CastMethod::Free));
    assert_eq!(game.object_view(selected).owner, other);
}

#[test]
fn the_death_gate_uses_toughness_and_wither_can_qualify_indestructible_creatures() {
    let _rules = fixture_rules::activate(&[
        (named("Hill Giant"), &WITHER_OBSERVER),
        (Card::GrizzlyBears, &ZERO_POWER),
    ]);
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let dealer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let zero_power = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    kill(&mut game, player, zero_power);
    settle(&mut game);
    assert_eq!(game.object_view(zero_power).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    let recipient = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    game.state.objects[recipient as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    assert!(game.keywords(dealer).contains(Keywords::WITHER));
    let bite = put(&mut game, player, "Bite Down", Zone::Hand);
    announce(
        &mut game,
        bite,
        &[Target::Card(dealer), Target::Card(recipient)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(recipient).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn the_graveyard_receipt_supports_zero_targets_and_rejects_reincarnations() {
    let _rules = fixture_rules::activate(&[(named("Soul-Guide Lantern"), &DEATH_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Soul-Guide Lantern", Zone::Battlefield);
    let marked = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    game.add_counter(marked, CounterKind::Impostor, 1);
    kill(&mut game, player, marked);
    assert_eq!(game.object_view(marked).zone, Zone::Graveyard);
    let death = game.object_ref(marked);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(marked),
        },
    );

    let checkpoint = game.snapshot();
    let mut no_target = game.clone();
    let mut indexed = game.clone();
    let finish = Action::FinishTargets;
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == finish)
        .unwrap();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut no_target, finish);
    assert_eq!(indexed.snapshot(), no_target.snapshot());
    settle(&mut no_target);
    assert_eq!(no_target.object_view(marked).zone, Zone::Exile);
    assert_eq!(no_target.object_view(other).zone, Zone::Graveyard);
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), game.snapshot());

    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut invalid_target = game.clone();
    invalid_target.move_object(other, Zone::Exile);
    settle(&mut invalid_target);
    assert_eq!(invalid_target.object_ref(marked), death);
    assert_eq!(invalid_target.object_view(marked).zone, Zone::Graveyard);

    game.move_object(marked, Zone::Exile);
    game.move_object(marked, Zone::Graveyard);
    assert_ne!(game.object_ref(marked), death);
    settle(&mut game);
    assert_eq!(game.object_view(marked).zone, Zone::Graveyard);
    assert_eq!(game.object_view(other).zone, Zone::Battlefield);
}

#[test]
fn a_death_receipt_excludes_and_exiles_both_meld_fronts() {
    let _rules = fixture_rules::activate(&[(named("Soul-Guide Lantern"), &DEATH_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let lantern = put(&mut game, player, "Soul-Guide Lantern", Zone::Battlefield);
    let front = put(
        &mut game,
        player,
        "Vanille, Cheerful l'Cie",
        Zone::Battlefield,
    );
    let companion = put(&mut game, player, "Fang, Fearless l'Cie", Zone::Battlefield);
    game.begin_step(Step::Main1);
    game.prepare_triggers();
    pass_pair(&mut game);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    let partner = game.object_ref(companion);
    act(&mut game, Action::ChooseEffectObject { object: partner });
    settle(&mut game);

    let spare = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let melded = game.observe(player).melded_permanents[0].object;
    game.add_counter(melded.card, CounterKind::Impostor, 1);
    kill(&mut game, player, melded.card);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseMeldOrder { .. })
    });
    // Place Ragnarok's own death trigger underneath the graveyard observer.
    let ragnarok_trigger = game
        .state
        .ordering_triggers
        .iter()
        .find(|item| item.source.is_some_and(|source| source.object == melded))
        .unwrap()
        .id;
    act(
        &mut game,
        Action::PutTrigger {
            id: ragnarok_trigger,
        },
    );
    for id in [lantern, spare] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    for id in [front, companion] {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(spare),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(front).zone, Zone::Exile);
    assert_eq!(game.object_view(companion).zone, Zone::Exile);
    assert_eq!(game.object_view(spare).zone, Zone::Battlefield);
}

const DAMAGE_MULTIPLIER: ReplacementSpec = ReplacementSpec::MultiplyControlledDamage(3);
const DAMAGE_INCREASE: ReplacementSpec =
    ReplacementSpec::ControlledNoncreatureDamageToCreatureBattleOrOpponentPlus(2);

const INCREASE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DAMAGE_INCREASE)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn mom_damage_replacement_checks_the_dealer_and_recipient() {
    const MULTIPLIER: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, DAMAGE_MULTIPLIER)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Short Bow"), &MULTIPLIER),
        (named("Doubling Season"), &INCREASE),
    ]);
    let p = Player::P0;
    for (name, to_self, to_walker, from_creature) in
        [("Short Bow", 3, 3, 3), ("Doubling Season", 1, 1, 1)]
    {
        let mut game = scenario(p);
        put(&mut game, p, name, Zone::Battlefield);
        let creature = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let battle = put(
            &mut game,
            p.other(),
            "@fixture/siege-front",
            Zone::Battlefield,
        );
        let walker = put(
            &mut game,
            p.other(),
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        game.add_counter(battle, CounterKind::Defense, 10);
        game.set_battle_protector(game.object_ref(battle), p);
        game.add_counter(walker, CounterKind::Loyalty, 10);
        let spell = put(&mut game, p, "Shock", Zone::Stack);
        let source = game.damage_source(spell);
        for target in [
            Target::Card(creature),
            Target::Card(battle),
            Target::Card(walker),
            Target::Player(p),
            Target::Player(p.other()),
        ] {
            game.apply_damage_batch(&[DamageEvent {
                source,
                target,
                amount: 1,
                combat: false,
                preventable: true,
            }]);
            assert!(!game.advance_replacements(false));
        }
        assert_eq!(game.object_view(creature).damage, 3);
        assert_eq!(game.counter_count(battle, CounterKind::Defense), 7);
        assert_eq!(
            game.counter_count(walker, CounterKind::Loyalty),
            10 - to_walker
        );
        assert_eq!(game.state.players[p.index()].life, 20 - to_self);
        assert_eq!(game.state.players[p.other().index()].life, 17);

        let source = game.damage_source(creature);
        game.apply_damage_batch(&[DamageEvent {
            source,
            target: Target::Player(p.other()),
            amount: 1,
            combat: true,
            preventable: true,
        }]);
        assert!(!game.advance_replacements(false));
        assert_eq!(
            game.state.players[p.other().index()].life,
            17 - from_creature
        );
    }
}

#[test]
fn mom_creature_or_battle_spell_can_be_countered() {
    const COUNTER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::spell(1 | BATTLE_KIND))),
            &[Instruction::Counter],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Negate"), &COUNTER)]);
    let p = Player::P0;
    for (name, legal) in [
        ("Grizzly Bears", true),
        ("@fixture/siege-front", true),
        ("Short Bow", false),
    ] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, name, Zone::Hand);
        let counter = put(&mut game, p.other(), "Negate", Zone::Hand);
        cast(&mut game, spell, None);
        if game.actor() != Some(p.other()) {
            act(&mut game, Action::Pass);
        }
        if legal {
            cast(&mut game, counter, Some(Target::Spell(spell)));
            settle(&mut game);
            assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        } else {
            reject(&mut game, Action::AnnounceCast { card: counter });
        }
    }
}

#[test]
fn mom_damage_from_two_groups_to_one_recipient_is_one_event() {
    const TARGET: TargetSpec = TargetSpec::one(TargetRule::OPPONENT);
    const DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[TARGET, TARGET]),
            &[Instruction::DamageByGroup { first: 4, other: 1 }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (named("Doubling Season"), &INCREASE),
        (named("Opt"), &DAMAGE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Doubling Season", Zone::Battlefield);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    announce(&mut game, spell, &[Target::Player(p.other()); 2]);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 13);
}

#[test]
fn mom_turn_damage_increase_applies_to_both_players_and_battles() {
    const TURN_DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::IncreaseDamageToPlayersOrBattlesThisTurn(2)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Opt"), &TURN_DAMAGE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    let attacker = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let ordinary = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let battle = put(
        &mut game,
        p.other(),
        "@fixture/siege-front",
        Zone::Battlefield,
    );
    game.add_counter(battle, CounterKind::Defense, 10);
    game.set_battle_protector(game.object_ref(battle), p);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(p.other())
            .player_or_battle_damage_increases
            .len(),
        1
    );

    for target in [
        Target::Player(p),
        Target::Player(p.other()),
        Target::Card(battle),
        Target::Card(ordinary),
    ] {
        game.apply_damage_batch(&[DamageEvent {
            source: game.damage_source(attacker),
            target,
            amount: 1,
            combat: true,
            preventable: true,
        }]);
        assert!(!game.advance_replacements(false));
    }
    assert_eq!(game.state.players[p.index()].life, 17);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    assert_eq!(game.counter_count(battle, CounterKind::Defense), 7);
    assert_eq!(game.object_view(ordinary).damage, 1);

    let turn = game.state.turn;
    for _ in 0..32 {
        if game.state.turn != turn {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    assert_ne!(game.state.turn, turn);
    assert!(game.observe(p).player_or_battle_damage_increases.is_empty());
}

#[test]
fn color_filtered_shield_tracks_live_creatures_and_expires_at_cleanup() {
    const SHIELD: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::PlayerHexproofThisTurn,
                Instruction::GrantPermanentsThisTurn(Keywords::HEXPROOF),
                Instruction::PreventControlledCreatureDamageFromColorsThisTurn(4 | 8),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &SHIELD)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let creature = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let to_lose = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let to_gain = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let walker = put(
            &mut game,
            player,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 10);
        let red = put(&mut game, opponent, "Shock", Zone::Exile);
        let black = put(&mut game, player, "Corrupted Conviction", Zone::Exile);
        let blue = put(&mut game, opponent, "Negate", Zone::Exile);
        let spell = put(&mut game, player, "Opt", Zone::Hand);

        cast(&mut game, spell, None);
        settle(&mut game);
        let shields = game.observe(opponent).creature_damage_shields;
        assert_eq!(shields.len(), 1);
        assert_eq!(
            shields[0].scope,
            CreatureDamageShieldScope::ControlledCreaturesFromColors(4 | 8)
        );
        let gained = game.object_ref(to_gain);
        let lost = game.object_ref(to_lose);
        game.change_controller(gained, player);
        game.change_controller(lost, opponent);
        assert!(game.keywords(creature).contains(Keywords::HEXPROOF));
        assert!(!game.keywords(to_gain).contains(Keywords::HEXPROOF));

        let hit = |game: &mut Game, source, target, preventable| {
            game.apply_damage_batch(&[DamageEvent {
                source: game.damage_source(source),
                target,
                amount: 1,
                combat: false,
                preventable,
            }]);
            assert!(!game.advance_replacements(false));
        };
        for (source, target, preventable) in [
            (red, Target::Card(creature), true),
            (black, Target::Card(to_gain), true),
            (blue, Target::Card(creature), true),
            (red, Target::Card(to_lose), true),
            (red, Target::Card(to_gain), false),
            (red, Target::Card(walker), true),
            (red, Target::Player(player), true),
        ] {
            hit(&mut game, source, target, preventable);
        }
        for card in [creature, to_lose, to_gain] {
            assert_eq!(game.object_view(card).damage, 1);
        }
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 9);
        assert_eq!(game.state.players[player.index()].life, 19);

        let turn = game.state.turn;
        for _ in 0..32 {
            if game.state.turn != turn {
                break;
            }
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::FinishAttackers | Action::FinishBlockers
                )
            });
        }
        assert_ne!(game.state.turn, turn);
        assert!(game.observe(player).creature_damage_shields.is_empty());
        assert!(!game.keywords(creature).contains(Keywords::HEXPROOF));
        hit(&mut game, red, Target::Card(creature), true);
        assert_eq!(game.object_view(creature).damage, 1);
    }
}

const OBLITERATOR: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDamagedBySourceTrackController,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::Sacrifice,
            players: PlayerSet::EventObjectController,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::DamageReceivedAmount,
            optional_skip: None,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn one_obliterator_uses_current_exact_dealer_or_its_latest_battlefield_controller() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OBLITERATOR)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut initial = scenario(player);
        let observer = put(&mut initial, player, "Hill Giant", Zone::Battlefield);
        let dealer = put(&mut initial, opponent, "Bear Cub", Zone::Battlefield);
        let ours = put(&mut initial, player, "Forest", Zone::Battlefield);
        let theirs = put(&mut initial, opponent, "Mountain", Zone::Battlefield);
        put(&mut initial, opponent, "Forest", Zone::Battlefield);
        let exact_dealer = initial.object_ref(dealer);
        let source = initial.damage_source(dealer);
        damage(
            &mut initial,
            &[DamageEvent {
                source,
                target: Target::Card(observer),
                amount: 1,
                combat: false,
                preventable: true,
            }],
        );
        let trigger = initial.state.stack.last().unwrap();
        assert_eq!(trigger.event_player, Some(opponent));
        assert_eq!(trigger.event_object.as_ref().unwrap().object, exact_dealer);

        let mut unchanged = initial.clone();
        pass_pair(&mut unchanged);
        assert_eq!(unchanged.actor(), Some(opponent));
        let object = unchanged.object_ref(theirs);
        act(&mut unchanged, Action::Sacrifice { object });
        assert_eq!(unchanged.object_view(theirs).zone, Zone::Graveyard);

        for returns in [false, true] {
            let mut game = initial.clone();
            game.record_control(exact_dealer, player, None);
            if returns {
                game.move_object(dealer, Zone::Graveyard);
                game.move_object(dealer, Zone::Battlefield);
                assert_eq!(game.object_view(dealer).controller, opponent);
                assert_ne!(game.object_ref(dealer), exact_dealer);
            }
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(player));
            let theirs = game.object_ref(theirs);
            reject(&mut game, Action::Sacrifice { object: theirs });
            let action = Action::Sacrifice {
                object: game.object_ref(ours),
            };
            let index = game
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let checkpoint = game.snapshot();
            let revision = game.revision();
            let mut indexed = game.clone();
            indexed.apply_index(player, revision, index).unwrap();
            act(&mut game, action);
            assert_eq!(game.snapshot(), indexed.snapshot());
            assert_eq!(game.object_view(ours).zone, Zone::Graveyard);
            assert_eq!(game.object_view(theirs.card).zone, Zone::Battlefield);
            indexed.restore(&checkpoint).unwrap();
            assert_eq!(
                indexed.apply_index(player, revision, index),
                Err(Error::StaleRevision)
            );
        }
    }
}

#[test]
fn one_obliterator_keeps_the_exact_damage_dealing_spell_after_it_leaves_the_stack() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &OBLITERATOR)]);
    for caster in [Player::P0, Player::P1] {
        let other = caster.other();
        let mut game = scenario(caster);
        let observer = put(&mut game, other, "Hill Giant", Zone::Battlefield);
        let first = put(&mut game, caster, "Forest", Zone::Battlefield);
        let second = put(&mut game, caster, "Island", Zone::Battlefield);
        let third = put(&mut game, caster, "Mountain", Zone::Battlefield);
        let foreign = put(&mut game, other, "Mountain", Zone::Battlefield);
        let shock = put(&mut game, caster, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Card(observer)));
        let exact_spell = game.state.stack.last().unwrap().source.unwrap().object;
        pass_pair(&mut game);
        assert_eq!(game.object_view(shock).zone, Zone::Graveyard);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.controller, other);
        assert_eq!(trigger.event_object.as_ref().unwrap().object, exact_spell);
        assert_eq!(trigger.damage_received.as_ref().unwrap().amount, 2);
        game.move_object(shock, Zone::Hand);
        assert_ne!(game.object_ref(shock), exact_spell);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(caster));
        let foreign_ref = game.object_ref(foreign);
        reject(
            &mut game,
            Action::Sacrifice {
                object: foreign_ref,
            },
        );
        for id in [first, second] {
            let object = game.object_ref(id);
            act(&mut game, Action::Sacrifice { object });
        }
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.object_view(third).zone, Zone::Battlefield);
        assert_eq!(game.object_view(foreign).zone, Zone::Battlefield);
    }
}

#[test]
fn independent_shields_use_live_artifact_creatures_and_an_exact_combat_exception() {
    const SHIELDS: CardRules = CardRules {
        effect: Effect::Creature(2, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::PreventDamageToArtifactCreaturesThisTurn,
                Instruction::PreventCombatDamageFromOtherCreaturesThisTurn,
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SHIELDS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let artifact = put(&mut game, p.other(), "Ornithopter", Zone::Battlefield);
    let events = [
        (first, Target::Player(p.other()), true),
        (second, Target::Player(p.other()), true),
        (second, Target::Player(p.other()), false),
        (first, Target::Card(artifact), false),
    ]
    .map(|(id, target, combat)| DamageEvent {
        source: game.damage_source(id),
        target,
        combat,
        amount: 1,
        preventable: true,
    });
    for event in events {
        damage(&mut game, &[event]);
    }
    assert_eq!(game.state.players[p.other().index()].life, 18);
    assert_eq!(game.object_view(artifact).damage, 0);
    game.state.step = Step::End;
    pass_pair(&mut game);
    let event = DamageEvent {
        source: game.damage_source(first),
        target: Target::Card(artifact),
        amount: 1,
        combat: false,
        preventable: true,
    };
    damage(&mut game, &[event]);
    assert_eq!(game.object_view(artifact).damage, 1);
}

#[test]
fn self_target_acquisition_binds_the_controlled_creature_of_the_required_subtype() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureSubtypeTargeted("Bear"),
            targets: TargetPlan::NONE,
            program: &[Instruction::grow(Subject::Entering, 0, 2)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let watcher = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let card = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, card, Some(Target::Card(bear)));
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(stats(&game, bear), (2, 4));
    assert_eq!(stats(&game, watcher), (2, 2));
    assert_eq!(game.object_view(bear).damage, 2);
}

#[test]
fn a_permanent_land_type_replacement_survives_cleanup_but_not_blink() {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
                2,
                TargetRelation::Any,
            ))),
            &[Instruction::SetFixedBasicLandType(BasicLandType::Swamp)],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(named("Opt"), &SPELL)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let land = put(&mut game, p, "Island", Zone::Battlefield);
    let card = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, card, Some(Target::Card(land)));
    settle(&mut game);
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert!(game.has_subtype(land, "Swamp"));
    assert!(!game.has_subtype(land, "Island"));
    game.move_object(land, Zone::Hand);
    game.move_object(land, Zone::Battlefield);
    assert!(game.has_subtype(land, "Island"));
    assert!(!game.has_subtype(land, "Swamp"));
}

#[test]
fn madness_payment_receipt_triggers_on_entry_only_for_the_alternate_cast() {
    const WATCHER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::Madness,
                targets: TargetPlan::NONE,
                program: &[Instruction::OfferMadnessCast(ManaCost {
                    generic: 0,
                    colored: RED,
                })],
            },
            TriggeredAbility {
                condition: TriggerCondition::SelfEntersMadnessPaid,
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(1)],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &WATCHER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let mut ordinary = game.clone();
    cast(&mut ordinary, creature, None);
    settle(&mut ordinary);
    assert_eq!(ordinary.state.players[p.index()].life, 20);
    let card = put(&mut game, p, "Seize the Spoils", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    let object = game.object_ref(creature);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    pass_pair(&mut game);
    let object = game.object_ref(creature);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    act(&mut game, Action::PayCosts { payment: RED });
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert!(game.on_battlefield(creature));
    assert_eq!(game.state.players[p.index()].life, 21);
}

const COMBAT_COPY_SOURCE: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceDealtCombatDamageToCreature,
        &[Instruction::CopySourceOntoCombatDamageRecipient],
    )],
    ..CardRules::EMPTY
};

const TOUGHNESS_DEATH_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureDiesWithMinimumToughness {
            relation: CastRelation::You,
            minimum: 4,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

#[test]
fn a_surviving_combat_recipient_becomes_the_departed_dealers_copiable_form() {
    let definition = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(definition, &COMBAT_COPY_SOURCE)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let original = spawn(&mut game, player, definition, Zone::Battlefield);
    let dealer = put(&mut game, player, "Mirror Image", Zone::Hand);
    let recipient = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let exact_recipient = game.object_ref(recipient);
    let blink = put(&mut game, defender, "Cloudshift", Zone::Hand);
    let plains = put(&mut game, defender, "Plains", Zone::Battlefield);
    game.add_counter(recipient, CounterKind::PlusOne, 1);
    cast(&mut game, dealer, None);
    pass_pair(&mut game);
    let blueprint = game.object_ref(original);
    act(
        &mut game,
        Action::ChooseEntryCopy {
            object: Some(blueprint),
        },
    );
    // Use the next appropriate combat for this exact existing permanent.
    game.state.objects[dealer as usize].summoning_sick = false;
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: dealer });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: recipient,
            attacker: dealer,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);

    assert_eq!(game.object_view(dealer).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dealer).name, "Mirror Image");
    assert_eq!(game.object_ref(recipient), exact_recipient);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.state.stack[0].targets.is_empty());

    let saved = game.snapshot();
    let seat = game.actor().unwrap();
    let pass_index = game
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Pass)
        .unwrap();
    let mut replay = game.clone();
    replay
        .apply_index(seat, game.revision(), pass_index)
        .unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), replay.snapshot());

    // Natural priority after the first combat-damage pass belongs to the
    // defender, who can return a fresh incarnation before the copy resolves.
    assert_eq!(game.actor(), Some(defender));
    let mut reentered = game.clone();
    choose(
        &mut reentered,
        |action| matches!(action, Action::TapMana { card, .. } if *card == plains),
    );
    cast(&mut reentered, blink, Some(Target::Card(recipient)));
    settle(&mut reentered);
    assert_ne!(reentered.object_ref(recipient), exact_recipient);
    assert_eq!(reentered.object_view(recipient).name, "Hill Giant");

    replay.restore(&saved).unwrap();
    pass_pair(&mut replay);
    act(&mut game, Action::Pass);
    assert_eq!(replay.snapshot(), game.snapshot());
    let recipient = game.object_view(recipient);
    assert_eq!(recipient.reference, exact_recipient);
    assert_eq!(recipient.controller, defender);
    assert_eq!(recipient.name, "Bear Cub");
    assert_eq!(recipient.counters.get(CounterKind::PlusOne), 1);
    assert_eq!(recipient.damage, 1);
}

#[test]
fn death_observer_uses_own_creatures_last_effective_toughness_before_the_batch() {
    let definition = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(definition, &TOUGHNESS_DEATH_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let observer = spawn(&mut game, player, definition, Zone::Battlefield);
        let qualified = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let below = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        for card in [qualified, opposing] {
            game.add_counter(card, CounterKind::PlusOne, 1);
        }
        let sweep = put(&mut game, player, "Day of Judgment", Zone::Hand);
        let mut replaced = game.clone();
        put(
            &mut replaced,
            player.other(),
            "Rest in Peace",
            Zone::Battlefield,
        );
        cast(&mut replaced, sweep, None);
        settle(&mut replaced);
        assert_eq!(replaced.object_view(observer).zone, Zone::Exile);
        assert_eq!(
            replaced.state.players[player.index()].cards_drawn_this_turn,
            0
        );

        cast(&mut game, sweep, None);
        pass_pair(&mut game);
        assert_eq!(game.object_view(observer).zone, Zone::Graveyard);
        assert_eq!(game.object_view(below).zone, Zone::Graveyard);
        while game
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::PutTrigger { .. }))
        {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
        assert_eq!(
            game.state.stack.len(),
            2,
            "observer and own 4-toughness creature"
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    }
}

#[test]
fn minimum_toughness_death_watchers_skip_a_wide_nonqualifying_batch() {
    let definition = named("Bear Cub");
    let _rules = fixture_rules::activate(&[(definition, &TOUGHNESS_DEATH_OBSERVER)]);
    let player = Player::P0;
    for (watchers, victims) in [(8, 8), (8, 32), (32, 8), (32, 32)] {
        let mut game = scenario(player);
        for _ in 0..watchers {
            let observer = spawn(&mut game, player, definition, Zone::Battlefield);
            game.state.objects[observer as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
        }
        for _ in 0..victims {
            put(&mut game, player, "Hill Giant", Zone::Battlefield);
        }
        let sweep = put(&mut game, player, "Day of Judgment", Zone::Hand);
        cast(&mut game, sweep, None);
        Game::take_departure_observer_rows();
        pass_pair(&mut game);
        let checked = Game::take_departure_observer_rows();
        assert!(game.state.stack.is_empty());
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
        assert!(
            checked > 0 && checked <= 8 * victims + watchers,
            "{watchers} observers and {victims} deaths examined {checked} observer rows"
        );
    }
}
