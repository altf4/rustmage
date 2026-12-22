//! Live mana purposes and the corresponding speculative payment checks.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const BLUE: Mana = [0, 1, 0, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];
const TWO_COLORLESS: Mana = [0, 0, 0, 0, 0, 2];

const GENERIC_ABILITY: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    sorcery: false,
    once_per_turn: false,
};
const TAP_ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
    ..GENERIC_ABILITY
};
const YASHARN_RULE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CantPayLifeOrSacrificeNonlandsForSpellsOrAbilities],
    }],
    ..CardRules::EMPTY
};
const MONUMENT_RULE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledPermanentColorlessTapManaBonus],
    }],
    ..CardRules::EMPTY
};
const ARTIFACT_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed(TWO_COLORLESS))],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Fixed(BLUE))],
            ..TAP_ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(TWO_COLORLESS))],
            ..TAP_ABILITY
        },
    ],
    ..CardRules::EMPTY
};

const THREE_MANA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            ..GENERIC_ABILITY.cost
        },
        ..GENERIC_ABILITY
    }],
    ..CardRules::EMPTY
};
const ROLE_SUBTYPES: &[&str] = &["Cleric", "Rogue", "Warrior", "Wizard"];
const RESTRICTED_LAND: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP_ABILITY,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality {
                    restriction: ManaRestriction::AnySubtypeSpellOrBattlefieldActivation(
                        ROLE_SUBTYPES,
                    ),
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..TAP_ABILITY
        },
    ],
    ..CardRules::EMPTY
};
const ROLE_ABILITY: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[GENERIC_ABILITY],
    ..CardRules::EMPTY
};
const ROLE_HAND_ABILITY: CardRules = CardRules {
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..GENERIC_ABILITY
    }],
    ..ROLE_ABILITY
};
const RESOLUTION_SACRIFICE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::MaySacrificeAnyNumber(SacrificeFilter {
            kinds: 1,
            keywords: Keywords::NONE,
            other: false,
            source_only: false,
            nonland: false,
            tokens: None,
            artifact_enchantment_or_token: false,
            subtype: None,
        })],
    ),
    ..CardRules::EMPTY
};
const PAID_LAND: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::PayLife(3),
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn produce(card: CardId, ability: u16, production: Mana) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production,
    }
}

fn finish_announcement(game: &mut Game) {
    for _ in 0..16 {
        if game.state.pending == Pending::Priority {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts
                    | Action::ChooseCastCost { .. }
                    | Action::FinishTargets
                    | Action::PayCosts { .. }
            )
        });
    }
    panic!("payment did not finish");
}

#[test]
fn life_and_nonland_sacrifice_costs_fail_for_spells_and_for_both_kinds_of_ability() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &YASHARN_RULE)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let source = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
        let staff = put(&mut game, p, "Staff of Compleation", Zone::Battlefield);
        let dog = put(&mut game, p, "Goldhound", Zone::Battlefield);
        let spell = put(&mut game, p, "Shock", Zone::Hand);
        let sacrifice_spell = put(&mut game, p, "Corrupted Conviction", Zone::Hand);
        game.state.players[p.index()].mana = [0; 6];
        reject(&mut game, produce(staff, 1, RED));
        reject(&mut game, activate(staff, 3));
        reject(&mut game, produce(dog, 0, RED));
        reject(&mut game, Action::AnnounceCast { card: spell });
        assert!(!game.legal_actions().iter().any(|action| {
            matches!(action, Action::AnnounceMana { card, .. } if *card == staff || *card == dog)
        }));

        let mut with_pool = game.clone();
        with_pool.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        reject(
            &mut with_pool,
            Action::AnnounceCast {
                card: sacrifice_spell,
            },
        );

        let wilds = put(&mut game, p, "Evolving Wilds", Zone::Battlefield);
        act(&mut game, activate(wilds, 0));
        finish_announcement(&mut game);
        assert_eq!(game.object_view(wilds).zone, Zone::Graveyard);
        assert!(game.on_battlefield(dog));

        let mut unblocked = with_pool.clone();
        unblocked.move_object(source, Zone::Graveyard);
        act(&mut unblocked, produce(staff, 1, RED));
        assert_eq!(
            unblocked.observe(p).players[p.index()].life,
            STARTING_LIFE - 2
        );
        assert!(unblocked.legal_actions().contains(&Action::AnnounceCast {
            card: sacrifice_spell
        }));
    }
}

#[test]
fn life_for_a_spell_is_blocked_while_paid_land_entry_stays_legal() {
    let island = named("Island");
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &YASHARN_RULE), (island, &PAID_LAND)]);
    let p = Player::P1;
    let mut game = scenario(p);
    spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, p, "Bitter Triumph", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let land = spawn(&mut game, p, island, Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    act(&mut game, Action::ChooseEntryLife { pay: true });
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE - 3);
    assert!(!game.object_view(land).tapped);

    let discard = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    act(&mut game, Action::BeginOrderedCosts);
    let clause = game
        .observe(p)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| row.clause == CastCostClause::Additional)
        .unwrap();
    act(
        &mut game,
        Action::ChooseCastCost {
            clause: clause as u16,
        },
    );
    reject(&mut game, Action::ChooseAdditionalLife);
    let object = game.object_ref(discard);
    act(&mut game, Action::ChooseAdditionalCost { object });
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE - 3);

    put(&mut game, p, "Kinzu of the Bleak Coven", Zone::Battlefield);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.move_object(ally, Zone::Graveyard);
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::PayResolutionLife);
    settle(&mut game);
    assert_eq!(game.object_view(ally).zone, Zone::Exile);
    assert_eq!(game.observe(p).players[p.index()].life, STARTING_LIFE - 5);
}

#[test]
fn an_optional_sacrifice_during_resolution_ignores_the_cast_and_activation_prohibition() {
    let spell = named("Opt");
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &YASHARN_RULE),
        (spell, &RESOLUTION_SACRIFICE),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, p, spell, Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let object = game.object_ref(creature);
    act(&mut game, Action::Sacrifice { object });
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}

#[test]
fn the_bonus_uses_original_colorless_tap_output_without_counting_its_own_mana() {
    let producer = named("Short Bow");
    let monument = named("Swiftfoot Boots");
    let _rules = fixture_rules::activate(&[(producer, &ARTIFACT_MANA), (monument, &MONUMENT_RULE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let rock = spawn(&mut game, p, producer, Zone::Battlefield);
    spawn(&mut game, p, monument, Zone::Battlefield);
    spawn(&mut game, p, monument, Zone::Battlefield);
    spawn(&mut game, p.other(), monument, Zone::Battlefield);
    game.state.players[p.index()].mana = [0; 6];

    for (slot, original, expected) in [
        (0, TWO_COLORLESS, [0, 0, 0, 0, 0, 4]),
        (1, BLUE, BLUE),
        (2, TWO_COLORLESS, TWO_COLORLESS),
    ] {
        let mut branch = game.clone();
        let action = produce(rock, slot, original);
        act(&mut branch, action);
        assert_eq!(branch.state.players[p.index()].mana, expected);
        assert!(branch.state.stack.is_empty());
        if slot == 2 {
            assert_eq!(branch.object_view(rock).zone, Zone::Graveyard);
        } else {
            assert!(branch.object_view(rock).tapped);
        }
    }
}

#[test]
fn a_nonland_tap_bonus_funds_an_announcement_with_raw_and_indexed_replay() {
    const TAP_ONLY: CardRules = CardRules {
        activated: &[ARTIFACT_MANA.activated[0]],
        ..ARTIFACT_MANA
    };
    let producer = named("Short Bow");
    let monument = named("Swiftfoot Boots");
    let _rules = fixture_rules::activate(&[
        (producer, &TAP_ONLY),
        (monument, &MONUMENT_RULE),
        (Card::HillGiant, &THREE_MANA),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let rock = spawn(&mut game, p, producer, Zone::Battlefield);
    let spender = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    game.state.players[p.index()].mana = [0; 6];
    reject(&mut game, activate(spender, 0));
    spawn(&mut game, p, monument, Zone::Battlefield);
    act(&mut game, activate(spender, 0));
    let payment = produce(rock, 0, TWO_COLORLESS);
    let checkpoint = game.snapshot();
    let revision = game.revision();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| action == &payment)
        .unwrap();
    indexed.apply_index(p, revision, index).unwrap();
    act(&mut game, payment.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 0, 0, 3]);
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, payment);
    assert_eq!(game.snapshot(), indexed.snapshot());
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn the_colored_land_route_accepts_multiple_spell_subtypes_and_the_selected_spell_face() {
    let land = named("Evolving Wilds");
    let wizard = named("Sleep-Cursed Faerie");
    let rogue = named("Network Disruptor");
    let pirate = named("Spyglass Siren");
    let rules = fixture_rules::activate(&[(land, &RESTRICTED_LAND)]);
    rules.pair_faces(pirate, wizard);
    let p = Player::P1;
    let mut game = scenario(p);
    let camp = spawn(&mut game, p, land, Zone::Battlefield);
    let modal = spawn(&mut game, p, pirate, Zone::Hand);
    let rogue = spawn(&mut game, p, rogue, Zone::Hand);
    game.state.players[p.index()].mana = [0; 6];
    reject(&mut game, Action::AnnounceCast { card: modal });

    for action in [
        Action::AnnounceBack { card: modal },
        Action::AnnounceCast { card: rogue },
    ] {
        let mut branch = game.clone();
        act(&mut branch, action);
        act(&mut branch, produce(camp, 1, BLUE));
        finish_announcement(&mut branch);
        assert!(branch.state.announcing.is_none());
        assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn the_colored_route_funds_battlefield_roles_and_the_independent_colorless_route_is_unrestricted() {
    let land = named("Evolving Wilds");
    let wizard = named("Sleep-Cursed Faerie");
    let rogue = named("Network Disruptor");
    let _rules = fixture_rules::activate(&[
        (land, &RESTRICTED_LAND),
        (wizard, &ROLE_ABILITY),
        (rogue, &ROLE_HAND_ABILITY),
        (Card::GrizzlyBears, &ROLE_ABILITY),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    let camp = spawn(&mut game, p, land, Zone::Battlefield);
    let wizard = spawn(&mut game, p, wizard, Zone::Battlefield);
    let in_hand = spawn(&mut game, p, rogue, Zone::Hand);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    game.state.players[p.index()].mana = [0; 6];

    let mut colored = game.clone();
    act(&mut colored, produce(camp, 1, BLUE));
    assert_eq!(
        colored.observe(p).mana_lots[0].restriction,
        ManaRestrictionView::AnySubtypeSpellOrBattlefieldActivation(ROLE_SUBTYPES)
    );
    reject(&mut colored, activate(in_hand, 0));
    reject(&mut colored, activate(bear, 0));
    act(&mut colored, activate(wizard, 0));
    finish_announcement(&mut colored);
    settle(&mut colored);
    assert_eq!(colored.state.players[p.index()].mana, [0; 6]);

    act(&mut game, produce(camp, 0, COLORLESS));
    act(&mut game, activate(bear, 0));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

const ROLLBACK_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttackControllerTax {
            amount: 2,
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

fn announce_taxed_attack(game: &mut Game, card: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
    assert!(matches!(game.state.pending, Pending::AttackPayment { .. }));
}

#[test]
fn restoring_a_payment_prohibition_rejects_the_dependent_retained_mana_event() {
    const LAND_PROHIBITOR: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed(COLORLESS))],
            ..TAP_ABILITY
        }],
        ..YASHARN_RULE
    };
    const SECOND_PRODUCER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[
            ActivatedAbility {
                cost: ActivationCost {
                    tap: true,
                    life: 2,
                    ..ActivationCost::ZERO
                },
                ..TAP_ABILITY
            },
            ARTIFACT_MANA.activated[2],
        ],
        ..CardRules::EMPTY
    };
    let producer = named("Short Bow");
    let tax = named("Swiftfoot Boots");
    let _rules = fixture_rules::activate(&[
        (Card::Forest, &LAND_PROHIBITOR),
        (producer, &SECOND_PRODUCER),
        (tax, &ROLLBACK_TAX),
    ]);
    let p = Player::P0;
    for (slot, output) in [(0, COLORLESS), (1, TWO_COLORLESS)] {
        let mut game = scenario(p);
        let attacker = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
        let provider = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
        let rock = spawn(&mut game, p, producer, Zone::Battlefield);
        spawn(&mut game, p.other(), tax, Zone::Battlefield);
        announce_taxed_attack(&mut game, attacker);
        reject(&mut game, produce(rock, slot, output));
        act(&mut game, produce(provider, 0, COLORLESS));
        assert_eq!(game.object_view(provider).zone, Zone::Graveyard);
        act(&mut game, produce(rock, slot, output));
        act(&mut game, Action::AbortAttackPayment);
        let keep = Action::ChooseManaRollback { keep: true };
        let reverse = Action::ChooseManaRollback { keep: false };
        let mut retained = game.clone();
        act(&mut retained, keep.clone());
        assert!(retained.observe(p).mana_rollback.unwrap().can_keep);
        act(&mut retained, keep.clone());
        assert_eq!(retained.object_view(provider).zone, Zone::Graveyard);

        act(&mut game, reverse.clone());
        assert_eq!(game.object_view(provider).zone, Zone::Battlefield);
        assert!(!game.observe(p).mana_rollback.unwrap().can_keep);
        reject(&mut game, keep);
        act(&mut game, reverse);
        assert_eq!(game.object_view(rock).zone, Zone::Battlefield);
        assert!(!game.object_view(rock).tapped);
        assert_eq!(game.state.players[p.index()].life, 20);
    }
}

#[test]
fn retaining_remove_all_payment_keeps_its_paid_counter_quantity() {
    const PRODUCER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[
            ActivatedAbility {
                cost: ActivationCost {
                    remove: Some((Some(CounterKind::Charge), 1)),
                    ..ActivationCost::ZERO
                },
                program: &[Instruction::AddMana(ManaProduction::Fixed(RED))],
                ..TAP_ABILITY
            },
            ActivatedAbility {
                cost: ActivationCost::ZERO,
                program: &[
                    Instruction::AllSourceCounterCost {
                        kind: CounterKind::Charge,
                    },
                    Instruction::AddMana(ManaProduction::Fixed(BLUE)),
                ],
                ..TAP_ABILITY
            },
        ],
        ..CardRules::EMPTY
    };
    let producer = named("Short Bow");
    let tax = named("Swiftfoot Boots");
    let _rules = fixture_rules::activate(&[(producer, &PRODUCER), (tax, &ROLLBACK_TAX)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let source = spawn(&mut game, p, producer, Zone::Battlefield);
    spawn(&mut game, p.other(), tax, Zone::Battlefield);
    game.add_counter(source, CounterKind::Charge, 2);
    let mut attack = game.clone();
    announce_taxed_attack(&mut attack, attacker);
    let remove_one = Action::ActivateMana {
        card: source,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::of(CounterKind::Charge, 1),
        production: RED,
    };
    reject(&mut attack, remove_one.clone());
    let remove_all = Action::AnnounceMana {
        card: source,
        ability: 1,
        counter_payment: Counters::default(),
        production: BLUE,
    };
    reject(&mut attack, remove_all.clone());
    // A real attack payment cannot contain either cost. Replay the
    // recorded activations at the rollback boundary independently.
    game.begin_combat_rollback(p);
    record_mana_receipt(&mut game, remove_one);
    let history = game.state.cast_rollback.take();
    act(&mut game, remove_all);
    game.state.cast_rollback = history;
    record_mana_receipt(&mut game, Action::PayCosts { payment: [0; 6] });
    assert_eq!(game.counter_count(source, CounterKind::Charge), 0);
    game.finish_cast_rollback(false);
    act(&mut game, Action::ChooseManaRollback { keep: false });
    let keep = Action::ChooseManaRollback { keep: true };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == keep)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(p, game.revision(), index).unwrap();
    act(&mut game, keep);
    assert_eq!(indexed.snapshot(), game.snapshot());
    assert_eq!(game.counter_count(source, CounterKind::Charge), 1);
}
