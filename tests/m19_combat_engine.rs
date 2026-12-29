//! Shared Core Set 2019 mechanics exercised with typed rules fixtures.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const EXACT_UNBLOCKABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[Instruction::CannotBeBlockedThisTurn(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};

const CONTROLLER_UNBLOCKABLE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ControlledCreaturesCannotBeBlockedThisTurn(
            PlayerSet::Controller,
        )],
    ),
    ..CardRules::EMPTY
};

const COLOR_EVASION: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesOfColor(
            1 << 2,
        )],
    }],
    ..CardRules::EMPTY
};

const SUBTYPE_EVASION: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OnlyBlockedByCreaturesOfSubtype(
            "Spirit",
        )],
    }],
    ..CardRules::EMPTY
};

const EXACT_SUBTYPE_EVASION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::OnlyBlockedBySubtypeThisTurn {
            subject: Subject::Targets,
            subtype: "Spirit",
        }],
    ),
    ..CardRules::EMPTY
};

const ATTACHED_UNBLOCKABLE: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachmentRule(
            Keywords::CANT_BE_BLOCKED,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn independent_blocking_restrictions_distinguish_exact_subjects_and_live_controller() {
    let exact = Card::from_name("Gird for Battle").unwrap();
    let continuous = Card::from_name("Root Snare").unwrap();
    let _rules = fixture_rules::activate(&[
        (exact, &EXACT_UNBLOCKABLE),
        (continuous, &CONTROLLER_UNBLOCKABLE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = spawn(&mut game, player, exact, Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(first), Target::Card(second)],
    );
    settle(&mut game);
    assert!(!game.can_block_pair(blocker, first));
    assert!(!game.can_block_pair(blocker, second));
    assert!(game.can_block_pair(blocker, other));

    let loss = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut game, loss, Some(Target::Card(first)));
    settle(&mut game);
    assert!(!game.can_block_pair(blocker, first));

    game.move_object(second, Zone::Exile);
    game.move_object(second, Zone::Battlefield);
    assert!(game.can_block_pair(blocker, second));

    let spell = spawn(&mut game, player, continuous, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(!game.can_block_pair(blocker, late));
    assert!(!game.can_block_pair(blocker, second));
    assert!(!game.can_block_pair(blocker, other));

    for _ in 0..2 {
        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
    }
    assert_eq!(game.state.active, player);
    for attacker in [first, second, other, late] {
        assert!(game.can_block_pair(blocker, attacker));
    }
}

#[test]
fn source_evasion_reads_live_blocker_qualities_and_attachment_rules_come_from_the_aura() {
    let color = Card::from_name("Hill Giant").unwrap();
    let subtype = Card::from_name("Grizzly Bears").unwrap();
    let subtype_spell = Card::from_name("Titanic Growth").unwrap();
    let aura = Card::from_name("Oakenform").unwrap();
    let _rules = fixture_rules::activate(&[
        (color, &COLOR_EVASION),
        (subtype, &SUBTYPE_EVASION),
        (subtype_spell, &EXACT_SUBTYPE_EVASION),
        (aura, &ATTACHED_UNBLOCKABLE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let color_source = spawn(&mut game, player, color, Zone::Battlefield);
    let subtype_source = spawn(&mut game, player, subtype, Zone::Battlefield);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let black = put(
        &mut game,
        player.other(),
        "Pestilent Spirit",
        Zone::Battlefield,
    );
    let multicolor = put(
        &mut game,
        player.other(),
        "Basilica Bell-Haunt",
        Zone::Battlefield,
    );
    let white = put(
        &mut game,
        player.other(),
        "Forbidding Spirit",
        Zone::Battlefield,
    );
    let green = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert!(!game.can_block_pair(black, color_source));
    assert!(!game.can_block_pair(multicolor, color_source));
    assert!(game.can_block_pair(white, color_source));
    assert!(game.can_block_pair(green, color_source));
    assert!(game.can_block_pair(white, subtype_source));
    assert!(!game.can_block_pair(green, subtype_source));
    game.state.active = player.other();
    assert!(game.can_block_pair(subtype_source, green));
    game.state.active = player;

    let alteration = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut game, alteration, Some(Target::Card(color_source)));
    settle(&mut game);
    assert!(game.can_block_pair(black, color_source));

    let spell = spawn(&mut game, player, subtype_spell, Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(recipient)));
    settle(&mut game);
    assert!(!game.can_block_pair(green, recipient));
    assert!(game.can_block_pair(white, recipient));

    let attachment = spawn(&mut game, player, aura, Zone::Hand);
    cast(&mut game, attachment, Some(Target::Card(recipient)));
    settle(&mut game);
    let alteration = put(&mut game, player, "Kasmina's Transmutation", Zone::Hand);
    cast(&mut game, alteration, Some(Target::Card(recipient)));
    settle(&mut game);
    assert!(!game.can_block_pair(white, recipient));
    game.move_object(attachment, Zone::Graveyard);
    assert!(game.can_block_pair(white, recipient));
    assert!(!game.can_block_pair(green, recipient));
}

const HEXPROOF_BYPASS: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 1,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::IgnoreOpposingPlayerAndCreatureHexproofThisTurn],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

const QUALIFIED_HEXPROOF: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::hexproof_from_color(ChoiceColor::Red),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Ward,
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterRelatedUnlessPayLife(2)],
    }],
    ..CardRules::EMPTY
};

const SACRIFICE_DEFENSE: CardRules = CardRules {
    effect: Effect::Creature(-2, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::PowerLessThanSourcePower],
            effect: BattlefieldGroupEffect::Grant(Keywords::INDESTRUCTIBLE),
        }],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};

const POWER_ATTACK: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::PowerAtLeast(4)],
            effect: BattlefieldGroupEffect::Modify {
                power: 1,
                toughness: 1,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::TRAMPLE,
            },
        }],
    }],
    ..CardRules::EMPTY
};

fn announce_first_ability(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn hexproof_bypass_follows_player_and_live_creatures_and_preserves_ward() {
    let tower = Card::from_name("Blast Zone").unwrap();
    let protected = Card::from_name("Bear Cub").unwrap();
    let _rules =
        fixture_rules::activate(&[(tower, &HEXPROOF_BYPASS), (protected, &QUALIFIED_HEXPROOF)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let source = spawn(&mut game, player, tower, Zone::Battlefield);
        let spell = put(&mut game, player, "Shock", Zone::Hand);
        game.state.players[opponent.index()].hexproof_until_end_turn = true;
        game.state.players[opponent.index()].hexproof_colors_until_end_turn =
            1 << ChoiceColor::Red.index();

        let mut absent = game.clone();
        act(&mut absent, Action::AnnounceCast { card: spell });
        reject(
            &mut absent,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );

        announce_first_ability(&mut game, source);
        settle(&mut game);
        assert!(game.object_view(source).tapped);
        game.move_object(source, Zone::Graveyard);

        // An object arriving under the opponent after activation still qualifies.
        let late = spawn(&mut game, opponent, protected, Zone::Battlefield);
        let mut player_target = game.clone();
        cast(&mut player_target, spell, Some(Target::Player(opponent)));
        settle(&mut player_target);
        assert_eq!(
            player_target.observe(player).players[opponent.index()].life,
            18
        );

        let mut creature_target = game.clone();
        cast(&mut creature_target, spell, Some(Target::Card(late)));
        assert_eq!(creature_target.state.stack.len(), 2);
        act(&mut creature_target, Action::Pass);
        act(&mut creature_target, Action::Pass);
        assert_eq!(
            creature_target
                .observe(player)
                .resolution_payment
                .unwrap()
                .life,
            Some(2)
        );
        act(&mut creature_target, Action::DeclineResolutionLife);
        settle(&mut creature_target);
        assert_eq!(creature_target.object_view(late).damage, 0);

        let artifact = put(&mut game, opponent, "Witching Well", Zone::Battlefield);
        game.state.objects[artifact as usize].gained_keywords = Keywords::HEXPROOF;
        put(&mut game, player, "Candy Trail", Zone::Battlefield);
        let disenchant = put(&mut game, player, "Disenchant", Zone::Hand);
        let mut noncreature = game.clone();
        act(&mut noncreature, Action::AnnounceCast { card: disenchant });
        reject(
            &mut noncreature,
            Action::ChooseTarget {
                target: Target::Card(artifact),
            },
        );

        game.begin_step(Step::Cleanup);
        game.finish_cleanup();
        assert!(
            !game.observe(player).players[player.index()]
                .ignore_opposing_player_and_creature_hexproof
        );
    }
}

#[test]
fn power_qualified_cohorts_use_resolution_power_and_signed_sacrifice_lki() {
    let hitter = Card::from_name("Hill Giant").unwrap();
    let guard = Card::from_name("Centaur Courser").unwrap();
    let _rules = fixture_rules::activate(&[(hitter, &POWER_ATTACK), (guard, &SACRIFICE_DEFENSE)]);
    let player = Player::P0;
    let mut attack = scenario(player);
    let source = spawn(&mut attack, player, hitter, Zone::Battlefield);
    let high = put(&mut attack, player, "Bear Cub", Zone::Battlefield);
    let low = put(&mut attack, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut attack, player.other(), "Bear Cub", Zone::Battlefield);
    attack.add_counter(high, CounterKind::PlusOne, 2);
    attack.add_counter(enemy, CounterKind::PlusOne, 2);
    attack.begin_step(Step::BeginCombat);
    attack.give_priority();
    act(&mut attack, Action::Pass);
    act(&mut attack, Action::Pass);
    assert_eq!(attack.state.pending, Pending::Attackers);
    act(&mut attack, Action::Attack { card: source });
    act(&mut attack, Action::FinishAttackers);
    settle(&mut attack);
    for creature in [source, high] {
        assert_eq!(stats(&attack, creature).0, 5);
        assert!(attack.keywords(creature).contains(Keywords::TRAMPLE));
    }
    assert_eq!(stats(&attack, low).0, 2);
    assert!(!attack.keywords(low).contains(Keywords::TRAMPLE));
    assert!(!attack.keywords(enemy).contains(Keywords::TRAMPLE));

    let mut sacrifice = scenario(player);
    let source = spawn(&mut sacrifice, player, guard, Zone::Battlefield);
    let lower = put(&mut sacrifice, player, "Bear Cub", Zone::Battlefield);
    let equal = put(&mut sacrifice, player, "Grizzly Bears", Zone::Battlefield);
    sacrifice.state.objects[lower as usize].growth.power = -5;
    sacrifice.state.objects[equal as usize].growth.power = -4;
    announce_first_ability(&mut sacrifice, source);
    assert_eq!(sacrifice.object_view(source).zone, Zone::Graveyard);
    sacrifice.move_object(source, Zone::Battlefield);
    sacrifice.add_counter(source, CounterKind::PlusOne, 10);
    settle(&mut sacrifice);
    assert!(sacrifice.keywords(lower).contains(Keywords::INDESTRUCTIBLE));
    assert!(!sacrifice.keywords(equal).contains(Keywords::INDESTRUCTIBLE));
    assert!(
        !sacrifice
            .keywords(source)
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

const REFLEXIVE_ENTRY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibraryThenReflexiveEntry {
            effect: LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(1),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(7),
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: None,
            },
            ability: 0,
            kinds: 1,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::EventObjectPowerDamage],
    }],
    ..CardRules::EMPTY
};

const LIFELINK_ENTRANT: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};

#[test]
fn private_reflexive_entry_finishes_the_selection_and_damages_with_exact_lki() {
    let spell = Card::from_name("Opt").unwrap();
    let library_creature = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[
        (spell, &REFLEXIVE_ENTRY),
        (library_creature, &LIFELINK_ENTRANT),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, spell, Zone::Hand);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let target = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let entrant = spawn(&mut game, player, library_creature, Zone::Library);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(opponent).library_selection.is_none());
    assert_eq!(
        game.observe(player).library_selection.unwrap().candidates,
        [game.object_ref(entrant)],
    );
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    settle(&mut declined);
    assert_eq!(declined.object_view(entrant).zone, Zone::Library);
    assert_eq!(declined.object_view(target).zone, Zone::Battlefield);

    act(&mut game, Action::SelectLibrary { card: entrant });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(entrant).zone, Zone::Battlefield);
    assert!(game.observe(player).library_selection.is_none());
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    cast(&mut game, shock, Some(Target::Card(entrant)));
    settle(&mut game);
    assert_eq!(game.object_view(entrant).zone, Zone::Graveyard);
    assert_eq!(game.object_view(target).zone, Zone::Graveyard);
    assert_eq!(game.observe(player).players[player.index()].life, 24);
}

const SLEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: false,
        })),
        &[Instruction::TapPermanentsAndPreventPlayersNextUntap {
            players: PlayerSet::Targeted,
            kinds: 1,
        }],
    ),
    ..CardRules::EMPTY
};

const OFF_TURN_UNTAP: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::UntapControlledCreaturesDuringOtherUntapSteps],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_fixed_seats_next_untap_lock_tracks_exact_creatures_including_already_tapped_ones() {
    use rustmage_core::engine::untap_rules::UntapCause;

    let sleep = Card::from_name("Opt").unwrap();
    let provider = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(sleep, &SLEEP), (provider, &OFF_TURN_UNTAP)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, sleep, Zone::Hand);
    spawn(&mut game, player, provider, Zone::Battlefield);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let already_tapped = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let stolen = put(&mut game, opponent, "Pestilent Spirit", Zone::Battlefield);
    let flickered = put(&mut game, opponent, "Forbidding Spirit", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let unaffected = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[already_tapped as usize].tapped = true;
    cast(&mut game, spell, Some(Target::Player(opponent)));
    settle(&mut game);
    assert!(!game.object_view(land).tapped);
    assert!(!game.object_view(unaffected).tapped);
    for id in [creature, already_tapped, stolen, flickered] {
        assert!(game.object_view(id).tapped);
    }

    game.untap_objects(&[creature], UntapCause::Effect);
    assert!(!game.object_view(creature).tapped);
    game.state.objects[creature as usize].tapped = true;
    game.add_counter(creature, CounterKind::Stun, 1);
    game.change_controller(game.object_ref(stolen), player);
    game.untap_active_player();
    assert!(!game.object_view(stolen).tapped);
    game.state.objects[stolen as usize].tapped = true;

    game.move_object(flickered, Zone::Exile);
    game.move_object(flickered, Zone::Battlefield);
    let late = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    for id in [flickered, late, unaffected] {
        game.state.objects[id as usize].tapped = true;
    }

    game.state.active = opponent;
    game.skip_next_untap_step(opponent);
    game.begin_turn();
    assert_eq!(game.state.step, Step::Upkeep);
    assert!(game.object_view(creature).tapped);
    assert!(game.object_view(stolen).tapped);

    game.untap_active_player();
    assert!(game.object_view(creature).tapped);
    assert!(game.object_view(already_tapped).tapped);
    assert!(game.object_view(stolen).tapped);
    assert_eq!(game.counter_count(creature, CounterKind::Stun), 1);
    for id in [flickered, late, unaffected] {
        assert!(!game.object_view(id).tapped);
    }

    game.untap_active_player();
    assert!(game.object_view(creature).tapped);
    assert_eq!(game.counter_count(creature, CounterKind::Stun), 0);
    assert!(!game.object_view(already_tapped).tapped);
    assert!(!game.object_view(stolen).tapped);
}

const DEFENDER_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::ControlledCombatDamageByToughnessWithKeyword(Keywords::DEFENDER),
            StaticAbilityFragment::ControlledAttackWithoutDefender,
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureWithKeyword(
            Keywords::DEFENDER,
        )),
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};

const FLYING_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureAttacksWithKeyword {
            relation: CastRelation::Any,
            keyword: Keywords::FLYING,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};

const ATTACHED_BLOCKS: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::DestroyEventPermanent],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(-6, 0)],
    }],
    ..CardRules::EMPTY
};

fn advance_combat(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..24 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::AssignDamage { .. }
            )
        });
    }
    panic!("combat decision not reached");
}

#[test]
fn defender_entry_and_toughness_damage_only_apply_to_the_qualified_creatures() {
    let source = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(source, &DEFENDER_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    spawn(&mut game, player, source, Zone::Battlefield);
    let wall = put(&mut game, player, "Wall of Mist", Zone::Battlefield);
    let reprint = put(&mut game, player, "Wall of Mist", Zone::Hand);
    let normal = put(&mut game, player, "Goblin Locksmith", Zone::Battlefield);
    let ordinary = put(&mut game, player, "Bear Cub", Zone::Hand);

    let card = game.top_library_card(player).unwrap();
    cast(&mut game, ordinary, None);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Library);
    cast(&mut game, reprint, None);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Hand);
    assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    assert_eq!(stats(&game, wall), (0, 5));
    assert_eq!(stats(&game, normal), (2, 1));

    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_combat(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: wall });
    act(&mut game, Action::Attack { card: normal });
    act(&mut game, Action::FinishAttackers);
    advance_combat(&mut game, |game| game.state.pending == Pending::Blockers);
    act(&mut game, Action::FinishBlockers);
    advance_combat(&mut game, |game| game.state.step == Step::Main2);
    assert_eq!(
        game.observe(player).players[player.other().index()].life,
        13
    );
}

#[test]
fn flying_observer_triggers_for_each_declared_flyer_on_either_seat() {
    let observer = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(observer, &FLYING_OBSERVER)]);
    for actor in [Player::P0, Player::P1] {
        let owner = Player::P0;
        let mut game = scenario(actor);
        spawn(&mut game, owner, observer, Zone::Battlefield);
        let one = put(&mut game, actor, "Healer's Hawk", Zone::Battlefield);
        let two = put(&mut game, actor, "Watcher in the Mist", Zone::Battlefield);
        let ground = put(&mut game, actor, "Bear Cub", Zone::Battlefield);
        let _held_back = put(&mut game, actor, "Healer's Hawk", Zone::Battlefield);

        game.begin_step(Step::BeginCombat);
        game.give_priority();
        advance_combat(&mut game, |g| g.state.pending == Pending::Attackers);
        for card in [one, two, ground] {
            act(&mut game, Action::Attack { card });
        }
        act(&mut game, Action::FinishAttackers);
        advance_combat(&mut game, |g| g.state.pending == Pending::Blockers);
        assert_eq!(game.state.players[owner.index()].cards_drawn_this_turn, 2);
        assert_eq!(
            game.state.players[owner.other().index()].cards_drawn_this_turn,
            0
        );
    }
}

#[test]
fn attachment_blocks_trigger_keeps_the_exact_blocker_after_the_aura_is_destroyed() {
    let aura = Card::from_name("Oakenform").unwrap();
    let _rules = fixture_rules::activate(&[(aura, &ATTACHED_BLOCKS)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let blocker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let attacker = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let aura = spawn(&mut game, player, aura, Zone::Hand);
    let answer = put(&mut game, opponent, "Disenchant", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(blocker)));
    settle(&mut game);

    let mut attacking = game.clone();
    attacking.begin_step(Step::BeginCombat);
    attacking.give_priority();
    advance_combat(&mut attacking, |g| g.state.pending == Pending::Attackers);
    act(&mut attacking, Action::Attack { card: blocker });
    act(&mut attacking, Action::FinishAttackers);
    advance_combat(&mut attacking, |g| g.state.pending == Pending::Blockers);
    assert_eq!(attacking.object_view(blocker).zone, Zone::Battlefield);

    game.state.active = opponent;
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_combat(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    advance_combat(&mut game, |g| g.state.pending == Pending::Blockers);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.state.stack.len(), 1);
    game.state.players[opponent.index()].mana = [2; 6];
    cast(&mut game, answer, Some(Target::Card(aura)));
    settle(&mut game);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    advance_combat(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.observe(player).players[player.index()].life, 20);
}

#[test]
fn pauper_tap_creatures_follows_the_target_players_live_team() {
    const TAP: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::ControlledBy {
                    players: PlayerSet::Targeted,
                    kinds: 1,
                },
                predicates: &[],
                effect: BattlefieldGroupEffect::Tap,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &TAP)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    let ours = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let switched = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Player(p.other())));
    g.record_control(g.object_ref(switched), p, None);
    let late = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    settle(&mut g);
    assert!(g.object_view(late).tapped);
    for id in [ours, land, switched] {
        assert!(!g.object_view(id).tapped);
    }
}
