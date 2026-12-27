//! Shared Rivals green and transforming-card engine rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ACTIVATE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
const LINKED_HAND: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: Some(false),
    artifact_enchantment_or_token: false,
    subtype: None,
};
const GATEWAY: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileFromHandLinked,
                players: PlayerSet::Controller,
                filter: LINKED_HAND,
                amount: 1,
                optional_skip: None,
            },
            Instruction::IfLinkedExileDistinctManaValues {
                minimum: 5,
                skip: 3,
            },
            Instruction::GainLife(PlayerSet::Controller, 5),
            Instruction::UntapSource,
            Instruction::TransformSource,
        ],
        ..ACTIVATE
    }],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activate_target(game: &mut Game, source: CardId, target: Option<CardId>) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    pay(game);
}

fn choose_gateway_exile(game: &mut Game, gateway: CardId, choice: CardId) {
    activate_target(game, gateway, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(game.observe(Player::P0).effect_choice.is_some());
    assert!(game.observe(Player::P1).effect_choice.is_none());
    let object = game.object_ref(choice);
    act(game, Action::SelectResolutionExile { object });
    settle(game);
    assert_eq!(game.object_view(choice).zone, Zone::Exile);
}

#[test]
fn five_distinct_current_linked_mana_values_transform_after_a_private_hand_choice() {
    let front = card("Treasure Map");
    let back = card("Treasure Cove");
    let _rules = fixture_rules::activate(&[(front, &GATEWAY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let gateway = spawn(&mut game, player, front, Zone::Battlefield);
    let original = game.object_ref(gateway);
    let inputs: Vec<_> = [
        "Forest",
        "Opt",
        "Grizzly Bears",
        "Bear Cub",
        "Garruk's Uprising",
    ]
    .into_iter()
    .map(|name| put(&mut game, player, name, Zone::Hand))
    .collect();
    let keys: Vec<_> = (0..inputs.len())
        .map(|_| put(&mut game, player, "Manifold Key", Zone::Battlefield))
        .collect();
    for (&choice, &key) in inputs.iter().zip(&keys) {
        choose_gateway_exile(&mut game, gateway, choice);
        assert_eq!(game.object_view(gateway).card, front);
        assert!(game.object_view(gateway).tapped);
        assert_eq!(game.state.players[player.index()].life, 20);
        activate_target(&mut game, key, Some(gateway));
        settle(&mut game);
        assert!(!game.object_view(gateway).tapped);
    }

    let fifth_value = put(&mut game, player, "Hill Giant", Zone::Library);
    let mut lost_link = game.clone();
    lost_link.move_object(inputs[0], Zone::Graveyard);
    choose_gateway_exile(&mut lost_link, gateway, fifth_value);
    assert_eq!(lost_link.object_view(gateway).card, front);
    assert!(lost_link.object_view(gateway).tapped);
    assert_eq!(lost_link.state.players[player.index()].life, 20);

    choose_gateway_exile(&mut game, gateway, fifth_value);
    assert_eq!(game.object_ref(gateway), original);
    assert_eq!(game.object_view(gateway).card, back);
    assert!(!game.object_view(gateway).tapped);
    assert_eq!(game.state.players[player.index()].life, 25);
}

const POWER_CEILING: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtMost(2)],
    }],
    ..CardRules::EMPTY
};

fn block_choices(game: &mut Game, attackers: &[CardId]) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    for _ in 0..16 {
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
    for _ in 0..16 {
        if game.state.pending == Pending::Blockers {
            break;
        }
        act(game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::Blockers);
}

#[test]
fn an_attackers_live_power_ceiling_limits_only_its_own_blockers() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &POWER_CEILING)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let evader = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let ordinary = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let two = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let three = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let growth = put(&mut game, opponent, "Giant Growth", Zone::Hand);
    let blank = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    let block = |blocker, attacker| Action::Block { blocker, attacker };

    let mut blanked = game.clone();
    cast(&mut blanked, blank, Some(Target::Card(evader)));
    settle(&mut blanked);
    block_choices(&mut blanked, &[evader, ordinary]);
    assert!(blanked.legal_actions().contains(&block(two, evader)));

    let mut pumped = game.clone();
    act(&mut pumped, Action::Pass);
    cast(&mut pumped, growth, Some(Target::Card(two)));
    settle(&mut pumped);
    block_choices(&mut pumped, &[evader, ordinary]);
    assert!(pumped.legal_actions().contains(&block(two, evader)));

    block_choices(&mut game, &[evader, ordinary]);
    reject(&mut game, block(two, evader));
    assert!(game.legal_actions().contains(&block(two, ordinary)));
    act(&mut game, block(three, evader));
    act(&mut game, block(two, ordinary));
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.blocks.len(), 2);
}

const DEATH_RETURN: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::creature_you_control(),
            predicate: &TargetPredicate::OtherThanSource,
        })),
        program: &[
            Instruction::FightSource,
            Instruction::DelaySourceDiesThisTurn { ability: 0 },
        ],
        ..ACTIVATE
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnDepartedSourceTransformedUnderControl],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_borrowed_source_that_dies_after_fighting_returns_under_the_activator() {
    let front = card("Edgar, Charmed Groom");
    let back = card("Edgar Markov's Coffin");
    let _rules = fixture_rules::activate(&[(front, &DEATH_RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player.other(), front, Zone::Battlefield);
    let owner = game.object_view(source).owner;
    let original = game.object_ref(source);
    let control = put(&mut game, player, "In Bolas's Clutches", Zone::Hand);
    let enemy = put(&mut game, player.other(), "Unsummon", Zone::Hand);
    let other = put(&mut game, player, "Gigantosaurus", Zone::Battlefield);
    cast(&mut game, control, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).controller, player);
    activate_target(&mut game, source, Some(other));

    let mut lost_target = game.clone();
    act(&mut lost_target, Action::Pass);
    cast(&mut lost_target, enemy, Some(Target::Card(other)));
    settle(&mut lost_target);
    assert_eq!(lost_target.object_view(source).card, front);
    assert_eq!(lost_target.object_view(source).damage, 0);
    assert!(lost_target.observe(player).delayed_target_events.is_none());

    settle(&mut game);
    assert_eq!(game.object_view(other).damage, 4);
    let returned = game.object_view(source);
    assert_eq!(returned.card, back);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.owner, owner);
    assert_eq!(returned.controller, player);
    assert_ne!(returned.reference, original);
}

#[test]
fn a_delayed_source_death_watches_only_the_resolving_incarnation() {
    let front = card("Edgar, Charmed Groom");
    let back = card("Edgar Markov's Coffin");
    let _rules = fixture_rules::activate(&[(front, &DEATH_RETURN)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, front, Zone::Battlefield);
    let victim = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    let destroy = put(&mut game, player, "Murder", Zone::Hand);
    activate_target(&mut game, source, Some(victim));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).damage, 2);

    let mut watched = game.clone();
    cast(&mut watched, destroy, Some(Target::Card(source)));
    settle(&mut watched);
    assert_eq!(watched.object_view(source).card, back);

    let original = game.object_ref(source);
    cast(&mut game, bounce, Some(Target::Card(source)));
    settle(&mut game);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_ne!(game.object_ref(source), original);
    cast(&mut game, destroy, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).card, front);
}

#[test]
fn ghalta_shares_its_rat_colony_power_count_across_a_wide_cast_quote() {
    let player = Player::P0;
    let mut previous_walks = None;
    for (width, unrelated) in [(8, 96), (64, 224)] {
        let mut game = scenario(player);
        let ghalta = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Hand);
        for _ in 0..unrelated {
            put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        }
        for _ in 0..width {
            put(&mut game, player, "Rat Colony", Zone::Battlefield);
        }
        game.state.players[player.index()].mana = [0, 0, 0, 0, 2, 0];
        Game::take_controlled_rat_count_rows();
        let offered = game.legal_actions();
        let rows = Game::take_controlled_rat_count_rows();
        let arena = game.state.objects.len();
        assert_eq!(rows % arena, 0);
        let walks = rows / arena;
        assert!(
            (1..=4).contains(&walks),
            "{width} Rats took {walks} Rat count walks to quote Ghalta"
        );
        if let Some(previous) = previous_walks {
            assert_eq!(walks, previous);
        }
        previous_walks = Some(walks);
        assert!(offered.contains(&Action::AnnounceCast { card: ghalta }));

        let mut too_little_green = game.clone();
        too_little_green.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
        reject(&mut too_little_green, Action::AnnounceCast { card: ghalta });
        cast(&mut game, ghalta, None);
        settle(&mut game);
        assert_eq!(stats(&game, ghalta), (12, 12));
        assert!(game.keywords(ghalta).contains(Keywords::TRAMPLE));
    }
}

fn sacrifice_for_red(game: &mut Game, skirk: CardId) {
    let subject = game.object_ref(skirk);
    choose(
        game,
        |action| matches!(action, Action::AnnounceMana { card, .. } if *card == skirk),
    );
    act(game, Action::ChooseAdditionalCost { object: subject });
    if game.object_view(skirk).zone == Zone::Battlefield {
        pay(game);
    }
    assert_eq!(game.object_view(skirk).zone, Zone::Graveyard);
}

#[test]
fn ghalta_prices_signed_power_and_locks_its_quote_before_mana_activation() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ghalta = put(&mut game, player, "Ghalta, Primal Hunger", Zone::Hand);
    let small = put(&mut game, player, "Torch Courier", Zone::Battlefield);
    let dreadmaw = put(&mut game, player, "Colossal Dreadmaw", Zone::Battlefield);
    let skirk = put(&mut game, player, "Skirk Prospector", Zone::Battlefield);
    let announcement = Action::AnnounceCast { card: ghalta };
    game.state.players[player.index()].mana = [0, 0, 0, 0, 2, 2];

    let mut signed = game.clone();
    signed.move_object(skirk, Zone::Graveyard);
    let mut early_mana = game.clone();
    sacrifice_for_red(&mut early_mana, skirk);
    early_mana.state.players[player.index()].mana[5] = 1;
    reject(&mut early_mana, announcement.clone());

    act(&mut game, announcement.clone());
    sacrifice_for_red(&mut game, skirk);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, ghalta), (12, 12));
    assert_eq!(
        game.state.players[player.index()]
            .mana
            .iter()
            .copied()
            .sum::<u32>(),
        1
    );

    signed.state.objects[small as usize].growth.power = -3;
    signed.state.players[player.index()].mana = [0, 0, 0, 0, 2, 5];
    reject(&mut signed, announcement.clone());
    signed.state.players[player.index()].mana[5] = 6;
    assert!(signed.legal_actions().contains(&announcement));
    signed.state.objects[dreadmaw as usize].growth.power = -7;
    signed.state.players[player.index()].mana[5] = 9;
    reject(&mut signed, announcement.clone());
    signed.state.players[player.index()].mana[5] = 10;
    act(&mut signed, announcement);
    pay(&mut signed);
    settle(&mut signed);
    assert_eq!(stats(&signed, ghalta), (12, 12));
}

const HATCHLING: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::GrantSubtypeCastAsThoughFlashThisTurn("Dinosaur"),
                Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::SpellCastSubtypeThisTurn("Dinosaur"),
                    ability: 1,
                    once: false,
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantCastSpellTrigger(2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfEnters),
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::OtherThanSource,
            })),
            program: &[
                Instruction::If {
                    guard: StepGuard::SourceCreature,
                    skip: 2,
                },
                Instruction::MayIfTargetGroupsPresent {
                    groups: &[0],
                    skip: 1,
                },
                Instruction::FightSource,
            ],
        },
    ],
    ..CardRules::EMPTY
};

fn advance_to_resolution_action(game: &mut Game, wanted: &Action) {
    for _ in 0..16 {
        if game.legal_actions().contains(wanted) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("missing resolution action {wanted:?}");
}

fn target_granted_fight(game: &mut Game, creature: CardId) {
    let action = Action::ChooseTarget {
        target: Target::Card(creature),
    };
    advance_to_resolution_action(game, &action);
    act(game, action);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn a_dead_source_grants_dinosaur_spells_flash_timing_and_each_its_own_fight() {
    let _rules = fixture_rules::activate(&[(card("Torch Courier"), &HATCHLING)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let hatchling = put(&mut game, player, "Torch Courier", Zone::Battlefield);
    let destroy = put(&mut game, player, "Murder", Zone::Hand);
    let dinosaur = put(&mut game, player, "Colossal Dreadmaw", Zone::Hand);
    let kindred = put(&mut game, player, "Firdoch Core", Zone::Hand);
    let ordinary = put(&mut game, player, "Bear Cub", Zone::Hand);
    let first_opponent = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let second_opponent = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let bounce = put(&mut game, opponent, "Unsummon", Zone::Hand);

    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: dinosaur });
    cast(&mut game, destroy, Some(Target::Card(hatchling)));
    settle(&mut game);
    assert_eq!(game.object_view(hatchling).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(opponent).players[player.index()].flash_subtypes_until_cleanup,
        vec!["Dinosaur"],
    );

    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: ordinary });
    cast(&mut game, dinosaur, None);
    target_granted_fight(&mut game, first_opponent);
    assert!(
        game.observe(opponent)
            .temporary_abilities
            .iter()
            .any(|grant| {
                grant.recipient == game.object_ref(dinosaur) && grant.grantor.card == hatchling
            })
    );

    let mut departed = game.clone();
    if departed.actor() != Some(opponent) {
        act(&mut departed, Action::Pass);
    }
    cast(&mut departed, bounce, Some(Target::Card(dinosaur)));
    settle(&mut departed);
    assert_eq!(departed.object_view(dinosaur).zone, Zone::Hand);
    assert_eq!(departed.object_view(first_opponent).zone, Zone::Battlefield);

    let accept = Action::ChooseOptional { accept: true };
    advance_to_resolution_action(&mut game, &accept);
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == accept)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, accept);
    settle(&mut game);
    settle(&mut indexed);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.object_view(first_opponent).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dinosaur).damage, 3);

    act(&mut game, Action::Pass);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: kindred })
    );
    cast(&mut game, kindred, None);
    target_granted_fight(&mut game, second_opponent);
    settle(&mut game);
    assert!(!game.is_creature(kindred));
    assert!(game.has_subtype(kindred, "Dinosaur"));
    assert_eq!(game.object_view(second_opponent).damage, 0);

    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(
        game.observe(opponent).players[player.index()]
            .flash_subtypes_until_cleanup
            .is_empty()
    );
}
