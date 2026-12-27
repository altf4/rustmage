//! Dominaria shared mechanics exercised through played typed fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::authored::{CardExtras, CardRules},
    cards::*,
    engine::*,
};

const LEGENDARY_FIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::creature_you_control()),
            TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
        ]),
        &[
            Instruction::SelectGroup(1),
            Instruction::IfTargetLegendary { group: 0, skip: 2 },
            Instruction::SelectGroup(0),
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn legendary_target_branch_uses_the_live_incarnation_and_independent_fight() {
    let spell = Card::from_name("Titanic Growth").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &LEGENDARY_FIGHT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let primary = put(
        &mut game,
        player,
        "Krenko, Tin Street Kingpin",
        Zone::Battlefield,
    );
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let blueprint = put(&mut game, player, "Centaur Courser", Zone::Battlefield);
    let fight = spawn(&mut game, player, spell, Zone::Hand);
    let polymorph = put(&mut game, player, "True Polymorph", Zone::Hand);
    let bounce = put(&mut game, player, "Disperse", Zone::Hand);
    let primary_ref = game.object_ref(primary);

    announce(
        &mut game,
        fight,
        &[Target::Card(primary), Target::Card(victim)],
    );
    let mut only_primary = game.clone();
    cast(&mut only_primary, bounce, Some(Target::Card(victim)));
    settle(&mut only_primary);
    assert_eq!(only_primary.object_view(victim).zone, Zone::Hand);
    assert_eq!(only_primary.counter_count(primary, CounterKind::PlusOne), 1);
    assert_eq!(only_primary.object_view(primary).damage, 0);

    let mut only_victim = game.clone();
    cast(&mut only_victim, bounce, Some(Target::Card(primary)));
    settle(&mut only_victim);
    assert_eq!(only_victim.object_view(primary).zone, Zone::Hand);
    assert_eq!(only_victim.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(only_victim.object_view(victim).damage, 0);

    let mut ordinary = game.clone();
    announce(
        &mut ordinary,
        polymorph,
        &[Target::Card(primary), Target::Card(blueprint)],
    );
    settle(&mut ordinary);
    assert_eq!(ordinary.object_ref(primary), primary_ref);
    assert!(!ordinary.object_view(primary).is_legendary());
    assert_eq!(ordinary.counter_count(primary, CounterKind::PlusOne), 0);
    assert_eq!(ordinary.object_view(primary).damage, 2);
    assert_eq!(ordinary.object_view(victim).zone, Zone::Graveyard);

    settle(&mut game);
    assert_eq!(game.object_ref(primary), primary_ref);
    assert_eq!(game.counter_count(primary, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(primary).damage, 2);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

const LAND_ANIMATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AnimatePermanentGroupUntilNextTurn {
            filters: &[BattlefieldFilter {
                kinds: 2,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
            base: (2, 2),
            keywords: Keywords::REACH
                .union(Keywords::INDESTRUCTIBLE)
                .union(Keywords::HASTE),
        }],
    ),
    ..CardRules::EMPTY
};

fn advance_to_turn(game: &mut Game, player: Player, later_than: u32) {
    for _ in 0..80 {
        if game.state.active == player && game.state.turn > later_than {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("next turn did not begin");
}

#[test]
fn permanent_group_animation_retains_land_types_and_expires_on_its_controllers_turn() {
    let spell = Card::from_name("Root Snare").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &LAND_ANIMATION)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let forest = put(&mut game, player, "Forest", Zone::Battlefield);
    let island = put(&mut game, player, "Island", Zone::Battlefield);
    let hall = put(&mut game, player, "Hall of Storm Giants", Zone::Battlefield);
    let opposing_land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let late = put(&mut game, player, "Mountain", Zone::Hand);
    let awakening = spawn(&mut game, player, spell, Zone::Hand);
    act(&mut game, Action::TapMana { card: forest });
    act(
        &mut game,
        Action::AnnounceActivate {
            card: hall,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(hall).has_subtype("Giant"));
    assert_eq!(stats(&game, hall), (7, 7));

    cast(&mut game, awakening, None);
    settle(&mut game);
    for land in [forest, island, hall] {
        let animated = game.object_view(land);
        assert_eq!(animated.kinds & 3, 3);
        assert_eq!(stats(&game, land), (2, 2));
        assert!(animated.has_subtype("Elemental"));
        assert!(animated.keywords.contains(Keywords::REACH));
        assert!(animated.keywords.contains(Keywords::INDESTRUCTIBLE));
        assert!(animated.keywords.contains(Keywords::HASTE));
    }
    assert!(game.object_view(forest).tapped);
    assert!(game.object_view(forest).has_subtype("Forest"));
    assert!(game.object_view(island).has_subtype("Island"));
    assert!(game.object_view(hall).has_subtype("Giant"));
    assert_eq!(game.object_view(opposing_land).kinds & 3, 2);
    let blue_before = game.state.players[player.index()].mana[1];
    act(&mut game, Action::TapMana { card: island });
    assert_eq!(game.state.players[player.index()].mana[1], blue_before + 1);
    act(&mut game, Action::PlayLand { card: late });
    assert_eq!(game.object_view(late).kinds & 3, 2);

    let mut blinked = game.clone();
    let prior = blinked.object_ref(island);
    blinked.move_object(island, Zone::Exile);
    blinked.move_object(island, Zone::Battlefield);
    assert_ne!(blinked.object_ref(island), prior);
    assert_eq!(blinked.object_view(island).kinds & 3, 2);

    game.change_controller(game.object_ref(hall), player.other());
    let turn = game.state.turn;
    advance_to_turn(&mut game, player.other(), turn);
    assert_eq!(game.object_view(island).kinds & 3, 3);
    assert_eq!(game.object_view(hall).kinds & 3, 3);
    assert!(!game.object_view(hall).has_subtype("Giant"));
    assert!(game.object_view(hall).has_subtype("Elemental"));
    let intervening_turn = game.state.turn;
    advance_to_turn(&mut game, player, intervening_turn);
    for land in [forest, island, hall] {
        assert_eq!(game.object_view(land).kinds & 3, 2);
        assert!(!game.object_view(land).tapped);
        assert!(!game.object_view(land).has_subtype("Elemental"));
    }
}

const EQUIPPED_BLOCK_TRIGGER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfBlocksOrBecomesBlockedByEquippedCreature,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleStepWithEventEquipmentThisTurn {
                step: TriggerStep::EndCombat,
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyEventEquipment],
        },
    ],
    ..CardRules::EMPTY
};

fn pass_pair_dom(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_combat_to(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::AssignDamage { .. })
        });
    }
    panic!("combat decision did not arrive");
}

fn declare_block_pairs(game: &mut Game, attacker: CardId, blockers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_combat_to(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    advance_combat_to(game, |game| game.state.pending == Pending::Blockers);
    for &blocker in blockers {
        act(game, Action::Block { blocker, attacker });
    }
    act(game, Action::FinishBlockers);
}

#[test]
fn equipped_block_pair_preserves_departure_attachments_before_and_after_scheduling() {
    let creature = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &EQUIPPED_BLOCK_TRIGGER)]);
    let player = Player::P0;
    for depart_before_scheduling in [true, false] {
        let mut game = scenario(player);
        let ooze = spawn(&mut game, player, creature, Zone::Battlefield);
        let bearer = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let second = put(
            &mut game,
            player.other(),
            "Kargan Intimidator",
            Zone::Battlefield,
        );
        let sword = put(&mut game, player.other(), "Short Sword", Zone::Battlefield);
        let bounce = put(&mut game, player, "Disperse", Zone::Hand);
        let strike = put(&mut game, player.other(), "Resolute Strike", Zone::Hand);
        let first_island = put(&mut game, player, "Island", Zone::Battlefield);
        let second_island = put(&mut game, player, "Island", Zone::Battlefield);
        let plains = put(&mut game, player.other(), "Plains", Zone::Battlefield);
        let bearer_ref = game.object_ref(bearer);
        let sword_ref = game.object_ref(sword);
        assert!(game.attach_equipment(sword_ref, bearer_ref));
        declare_block_pairs(&mut game, ooze, &[bearer, second]);
        let stack = game.observe(player).stack;
        assert_eq!(stack.len(), 1, "the unequipped blocker must not trigger");
        assert_eq!(stack[0].event_object.as_ref().unwrap().object, bearer_ref);

        if !depart_before_scheduling {
            pass_pair_dom(&mut game);
        }
        for island in [first_island, second_island] {
            act(&mut game, Action::TapMana { card: island });
        }
        cast(&mut game, bounce, Some(Target::Card(bearer)));
        pass_pair_dom(&mut game);
        assert_eq!(game.object_view(bearer).zone, Zone::Hand);
        assert_eq!(game.object_view(sword).attached_to, None);

        if game.actor() == Some(player) {
            act(&mut game, Action::Pass);
        }
        act(&mut game, Action::TapMana { card: plains });
        cast(&mut game, strike, Some(Target::Card(second)));
        pass_pair_dom(&mut game);
        act(
            &mut game,
            Action::ChooseEquipmentAttachment {
                equipment: Some(sword_ref),
            },
        );
        assert_eq!(
            game.object_view(sword).attached_to,
            Some(game.object_ref(second))
        );
        if depart_before_scheduling {
            pass_pair_dom(&mut game);
        }
        for viewer in [player, player.other()] {
            let delayed = game.observe(viewer).delayed_steps.unwrap();
            assert_eq!(delayed.len(), 1);
            let event = delayed[0].item.event_object.as_ref().unwrap();
            assert_eq!(event.object, bearer_ref);
            assert_eq!(
                event.facts,
                EventObjectFacts::AttachedEquipment(vec![sword_ref])
            );
        }
        advance_combat_to(&mut game, |game| {
            game.state.step == Step::EndCombat && !game.state.stack.is_empty()
        });
        assert_eq!(game.object_view(ooze).zone, Zone::Graveyard);
        assert_eq!(game.object_view(sword).zone, Zone::Battlefield);

        let saved = game.snapshot();
        let idx = game
            .legal_actions()
            .iter()
            .position(|action| *action == Action::Pass)
            .unwrap();
        let actor = game.actor().unwrap();
        pass_pair_dom(&mut game);
        let expected = game.snapshot();
        assert_eq!(game.object_view(sword).zone, Zone::Graveyard);
        game.restore(&saved).unwrap();
        game.apply_index(actor, game.revision(), idx).unwrap();
        act(&mut game, Action::Pass);
        assert_eq!(game.snapshot(), expected);
    }
}

#[test]
fn equipped_attackers_trigger_and_live_bearers_lose_only_the_current_equipment() {
    let creature = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &EQUIPPED_BLOCK_TRIGGER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let ooze = spawn(&mut game, player.other(), creature, Zone::Battlefield);
    let attacker = put(&mut game, player, "Centaur Courser", Zone::Battlefield);
    let spare = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let initial = put(&mut game, player, "Short Sword", Zone::Battlefield);
    let current = put(&mut game, player, "Short Sword", Zone::Battlefield);
    let attacker_ref = game.object_ref(attacker);
    let spare_ref = game.object_ref(spare);
    let initial_ref = game.object_ref(initial);
    let current_ref = game.object_ref(current);
    assert!(game.attach_equipment(initial_ref, attacker_ref));

    declare_block_pairs(&mut game, attacker, &[ooze]);
    assert_eq!(game.state.stack.len(), 1);
    pass_pair_dom(&mut game);
    let delayed = game.observe(player).delayed_steps.unwrap();
    assert_eq!(delayed[0].item.controller, player.other());
    assert_eq!(
        delayed[0].item.event_object.as_ref().unwrap().object,
        attacker_ref
    );
    // Use the real attachment executor to isolate the new continuous rule from equip timing.
    assert!(game.attach_equipment(initial_ref, spare_ref));
    assert!(game.attach_equipment(current_ref, attacker_ref));
    let ooze_ref = game.object_ref(ooze);
    game.move_object(ooze, Zone::Exile);
    assert_ne!(game.object_ref(ooze), ooze_ref);

    advance_combat_to(&mut game, |game| {
        game.state.step == Step::EndCombat && !game.state.stack.is_empty()
    });
    pass_pair_dom(&mut game);
    assert_eq!(game.object_view(attacker).zone, Zone::Battlefield);
    assert_eq!(game.object_view(initial).attached_to, Some(spare_ref));
    assert_eq!(game.object_view(current).zone, Zone::Graveyard);
}

const RETURN_FOR_LANDS: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ReturnLands(2),
                filter: SacrificeFilter {
                    kinds: 2,
                    other: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn two_land_return_cost_reserves_exact_objects_and_pays_with_the_same_lands() {
    let creature = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(creature, &RETURN_FOR_LANDS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, creature, Zone::Graveyard);
    let first = put(&mut game, player, "Forest", Zone::Battlefield);
    let borrowed = put(&mut game, player.other(), "Island", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
    let grave = put(&mut game, player, "Plains", Zone::Graveyard);
    let unsuitable = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let activate = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    let first_ref = game.object_ref(first);
    let borrowed_ref = game.object_ref(borrowed);
    game.change_controller(borrowed_ref, player);
    game.state.players[player.index()].mana = [0; 6];

    act(&mut game, activate);
    assert!(matches!(game.state.pending, Pending::AdditionalCost { .. }));
    for invalid in [foreign, grave, unsuitable] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let choose_first = Action::ChooseAdditionalCost { object: first_ref };
    act(&mut game, choose_first.clone());
    assert_eq!(game.object_view(first).zone, Zone::Battlefield);
    assert_eq!(game.object_view(borrowed).zone, Zone::Battlefield);
    reject(&mut game, choose_first);
    reject(&mut game, Action::Pass);

    let last = Action::ChooseAdditionalCost {
        object: borrowed_ref,
    };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| action == &last)
        .unwrap();
    act(&mut game, last);
    let expected = game.snapshot();
    game.restore(&saved).unwrap();
    game.apply_index(player, game.revision(), index).unwrap();
    assert_eq!(game.snapshot(), expected);
    assert_eq!(game.object_ref(first), first_ref);
    assert_eq!(game.object_ref(borrowed), borrowed_ref);
    act(&mut game, Action::TapMana { card: first });
    act(&mut game, Action::TapMana { card: borrowed });
    pay(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).owner, player.other());
    assert_eq!(game.object_view(foreign).zone, Zone::Battlefield);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
}

#[test]
fn returning_a_basic_land_uses_control_not_ownership_and_allows_tapping_it_first() {
    const ABILITY: ActivatedAbility = RETURN_FOR_LANDS.activated[0];
    const BASIC: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                colored: [0; 6],
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnBasicLands(1),
                    filter: ABILITY.cost.additional.unwrap().filter,
                }),
                ..ABILITY.cost
            },
            ..ABILITY
        }],
        ..RETURN_FOR_LANDS
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BASIC)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let nonbasic = put(&mut g, p, "Evolving Wilds", Zone::Battlefield);
    let borrowed = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let announce = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut g, announce.clone());
    let object = g.object_ref(borrowed);
    g.change_controller(object, p);
    g.state.players[p.index()].mana = [0; 6];
    act(&mut g, announce);
    let wrong = g.object_ref(nonbasic);
    reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
    act(&mut g, Action::ChooseAdditionalCost { object });
    act(&mut g, Action::TapMana { card: borrowed });
    pay(&mut g);
    assert_eq!(g.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(g.object_view(borrowed).owner, p.other());
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Hand);
}

const TIMED_MANA_SAGA: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantControlledCreatureActivationUntilNextTurn(
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantControlledCreatureActivationUntilNextTurn(
                0,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::any_color(1))],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const EXTRA_TURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExtraTurn {
            power_up_prohibited: false,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exact_mana_grants_survive_opposing_turn_and_expire_on_the_grantors_extra_turn() {
    let saga = Card::from_name("The World Spell").unwrap();
    let extra = Card::from_name("Root Snare").unwrap();
    let _rules = fixture_rules::activate(&[(saga, &TIMED_MANA_SAGA), (extra, &EXTRA_TURN)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut game, player, "Centaur Courser", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let late = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let saga = spawn(&mut game, player, saga, Zone::Hand);
    let extra = spawn(&mut game, player, extra, Zone::Hand);
    let bounce_saga = put(&mut game, player, "Disperse", Zone::Hand);
    let blue_spell = put(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, saga, None);
    pass_pair_dom(&mut game);
    assert!(matches!(
        game.state.stack.last().unwrap().kind,
        StackKind::TriggeredAbility { ability: 0 }
    ));
    cast(&mut game, bounce_saga, Some(Target::Card(saga)));
    settle(&mut game);
    assert_eq!(game.object_view(saga).zone, Zone::Hand);
    assert_eq!(
        game.observe(player)
            .self_granted_abilities
            .as_ref()
            .unwrap()
            .len(),
        2
    );
    cast(&mut game, late, None);
    settle(&mut game);
    let rows = game.observe(player).self_granted_abilities.unwrap();
    let make_mana = |source, production| Action::AnnounceSelfGrantedMana {
        source,
        grant_timestamp: rows[0].timestamp,
        counter_payment: Counters::default(),
        production,
    };
    let ally_mana = make_mana(game.object_ref(ally), [0, 1, 0, 0, 0, 0]);
    let stolen_ref = game.object_ref(stolen);
    assert!(
        rows.iter()
            .all(|row| row.expires_at_next_turn_of == Some(player))
    );
    let late_ref = game.object_ref(late);
    let enemy_ref = game.object_ref(enemy);
    reject(&mut game, make_mana(late_ref, [0, 1, 0, 0, 0, 0]));
    reject(&mut game, make_mana(enemy_ref, [0, 1, 0, 0, 0, 0]));

    let turn = game.state.turn;
    let mut extra_turn = game.clone();
    cast(&mut extra_turn, extra, None);
    settle(&mut extra_turn);
    advance_to_turn(&mut extra_turn, player, turn);
    assert_eq!(extra_turn.state.turn, turn + 1);
    assert!(extra_turn.observe(player).self_granted_abilities.is_none());
    reject(&mut extra_turn, ally_mana.clone());

    game.change_controller(stolen_ref, opponent);
    advance_to_turn(&mut game, opponent, turn);
    assert_eq!(game.actor(), Some(opponent));
    assert_eq!(game.observe(opponent).self_granted_abilities.unwrap(), rows);
    act(&mut game, make_mana(stolen_ref, [0, 0, 1, 0, 0, 0]));
    pay(&mut game);
    assert!(game.object_view(stolen).tapped);
    assert_eq!(game.state.players[opponent.index()].mana[2], 1);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    act(&mut game, Action::AnnounceCast { card: blue_spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(late),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    act(&mut game, ally_mana.clone());
    pay(&mut game);
    pay(&mut game);
    assert!(game.object_view(ally).tapped);
    assert_eq!(game.object_view(blue_spell).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(game.object_view(late).zone, Zone::Hand);

    let intervening = game.state.turn;
    advance_to_turn(&mut game, player, intervening);
    assert!(game.observe(player).self_granted_abilities.is_none());
    reject(&mut game, ally_mana);
}

#[test]
fn return_land_funding_preserves_the_selected_prefix_without_reserving_other_lands() {
    const MANA: [u32; 6] = [0, 0, 0, 0, 1, 1];
    const SACRIFICE_FOR_MANA: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed(MANA))],
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
        }],
        ..CardRules::EMPTY
    };
    let creature = Card::from_name("Hill Giant").unwrap();
    let producer = Card::from_name("Evolving Wilds").unwrap();
    let _rules = fixture_rules::activate(&[
        (creature, &RETURN_FOR_LANDS),
        (producer, &SACRIFICE_FOR_MANA),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, creature, Zone::Graveyard);
    let first = spawn(&mut game, player, producer, Zone::Battlefield);
    let second = put(&mut game, player, "Mountain", Zone::Battlefield);
    let third = put(&mut game, player, "Swamp", Zone::Battlefield);
    game.state.players[player.index()].mana = [0; 6];
    game.state.objects[second as usize].tapped = true;
    game.state.objects[third as usize].tapped = true;
    let select = |game: &Game, id| Action::ChooseAdditionalCost {
        object: game.object_ref(id),
    };

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let forbidden = select(&game, first);
    reject(&mut game, forbidden);
    let second_choice = select(&game, second);
    act(&mut game, second_choice);
    let third_choice = select(&game, third);
    act(&mut game, third_choice);
    act(
        &mut game,
        Action::ActivateMana {
            card: first,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: MANA,
        },
    );
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Battlefield);
    assert_eq!(game.object_view(third).zone, Zone::Battlefield);
    pay(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert_eq!(game.object_view(third).zone, Zone::Hand);
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
}
