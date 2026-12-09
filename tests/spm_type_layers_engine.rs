//! Exact permanent type effects and a controller-owned activation granted to a land.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const ARTIFACT_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    ..CardRules::EMPTY
};
const LEGENDARY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[
            Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::AddLegendaryCreatureTypes {
                subject: Subject::Targets,
                types: &["Spider", "Hero"],
            },
        ],
    ),
    ..CardRules::EMPTY
};

const LIZARD_FORM: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec {
            rule: TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::OtherThanSource,
            },
            min: 0,
            max: 1,
        }),
        program: &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::Permanent,
            },
            Instruction::ReplaceTargetCreatureForm(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Lizard"]),
                base: Some((4, 4)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::Permanent,
            }),
            Instruction::SetColors {
                subject: Subject::Targets,
                colors: ColorValue::Fixed(16),
                duration: AnimationDuration::Permanent,
            },
        ],
    }],
    ..CardRules::EMPTY
};

const LAND_GRANT: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 2,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    }))),
    aura: Some(AuraSpec {
        kinds: 2,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentActivation {
            ability: 0,
            tap_attachment: false,
        }],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::GrowScaled {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Count(CountFilter {
                zone: CountZone::Battlefield,
                relation: 0,
                kind: 1,
                exclude: 0,
                subtype: None,
                basic: false,
                other: false,
                cards_only: false,
            })),
            power: 1,
            toughness: 1,
        }],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn definition(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn legendary_and_added_creature_types_preserve_other_types_and_are_not_copied() {
    let gingerbrute = definition("Gingerbrute");
    let _rules = fixture_rules::activate(&[
        (definition("Opt"), &LEGENDARY),
        (gingerbrute, &ARTIFACT_CREATURE),
    ]);
    let mut game = scenario(Player::P0);
    let recipient = spawn(&mut game, Player::P0, gingerbrute, Zone::Battlefield);
    let spell = put(&mut game, Player::P0, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    let result = game.object_view(recipient);
    assert!(result.is_legendary());
    assert_eq!(result.kinds, 17);
    for subtype in ["Food", "Golem", "Spider", "Hero"] {
        assert!(result.has_subtype(subtype), "missing {subtype}");
    }
    game.expire_animations();
    assert!(game.object_view(recipient).is_legendary());

    let copy = put(&mut game, Player::P0, "Waxen Shapethief", Zone::Hand);
    cast(&mut game, copy, None);
    pass_pair(&mut game);
    let object = Some(game.object_ref(recipient));
    act(&mut game, Action::ChooseEntryCopy { object });
    settle(&mut game);
    let copy = game.object_view(copy);
    assert!(!copy.is_legendary());
    assert!(copy.has_subtype("Food"));
    assert!(!copy.has_subtype("Hero"));

    game.move_object(recipient, Zone::Exile);
    game.move_object(recipient, Zone::Battlefield);
    assert!(!game.object_view(recipient).is_legendary());
    assert!(!game.object_view(recipient).has_subtype("Spider"));
}

#[test]
fn setting_creature_form_removes_other_card_types_but_preserves_the_permanents_identity() {
    let gingerbrute = definition("Gingerbrute");
    let _rules = fixture_rules::activate(&[
        (definition("Savannah Lions"), &LIZARD_FORM),
        (definition("Opt"), &LEGENDARY),
        (gingerbrute, &ARTIFACT_CREATURE),
    ]);
    let mut game = scenario(Player::P0);
    let target = spawn(&mut game, Player::P1, gingerbrute, Zone::Battlefield);
    let legend = put(&mut game, Player::P0, "Opt", Zone::Hand);
    cast(&mut game, legend, Some(Target::Card(target)));
    settle(&mut game);
    let source = put(&mut game, Player::P0, "Savannah Lions", Zone::Hand);
    cast(&mut game, source, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);

    let result = game.object_view(target);
    assert_eq!(result.name, "Gingerbrute");
    assert_eq!(result.kinds, 1);
    assert_eq!(result.colors, 16);
    assert!(result.is_legendary());
    assert!(result.has_subtype("Lizard"));
    assert!(!result.has_subtype("Food"));
    assert!(!game.has_subtype(target, "Food"));
    assert!(result.card.has_subtype("Food"));
    assert!(!result.has_subtype("Golem"));
    assert!(!result.has_subtype("Spider"));
    assert!(!result.keywords.contains(Keywords::HASTE));
    assert!(!result.printed_abilities_available());
    assert_eq!(stats(&game, target), (5, 5));
    game.move_object(source, Zone::Graveyard);
    game.expire_animations();
    assert_eq!(game.object_view(target).kinds, 1);
    assert_eq!(stats(&game, target), (5, 5));

    let lizard_state = game.snapshot();
    game.change_object_form(
        result.reference,
        AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        },
        characteristic_layers::AnimationTypeMode::PreserveCardTypes,
    );
    let artifact = game.object_view(target);
    assert_eq!(artifact.reference, result.reference);
    assert_eq!(artifact.kinds, 17);
    assert!(artifact.has_subtype("Food"));
    assert!(game.has_subtype(target, "Food"));
    assert!(artifact.has_subtype("Lizard"));
    assert!(!artifact.has_subtype("Golem"));
    assert!(!result.has_subtype("Food"));

    assert!(game.expire_animations());
    assert!(!game.object_view(target).has_subtype("Food"));
    game.restore(&lizard_state).unwrap();
    assert_eq!(game.object_view(target), result);

    game.move_object(target, Zone::Exile);
    game.move_object(target, Zone::Battlefield);
    let original = game.object_view(target);
    assert_eq!(original.kinds, 17);
    assert!(original.keywords.contains(Keywords::HASTE));
    assert!(original.has_subtype("Food"));
    assert!(original.has_subtype("Golem"));
    assert!(!original.is_legendary());
}

#[test]
fn an_enchanted_land_grants_its_controller_a_sorcery_speed_activation() {
    let _rules = fixture_rules::activate(&[(definition("Ringing Strike Mastery"), &LAND_GRANT)]);
    let mut game = scenario(Player::P0);
    let land = put(&mut game, Player::P1, "Forest", Zone::Battlefield);
    let ally = put(&mut game, Player::P1, "Bear Cub", Zone::Battlefield);
    let opposing = put(&mut game, Player::P0, "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, Player::P0, "Ringing Strike Mastery", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(land))
    );
    let action = Action::AnnounceAttachedAbility {
        grantor: game.object_ref(aura),
        ability: 0,
    };
    reject(&mut game, action.clone());

    act(&mut game, Action::Pass);
    reject(&mut game, action.clone());
    game.state.active = Player::P1;
    game.state.priority = Player::P1;
    game.state.passes = 0;
    game.state.players[1].mana = [0; 6];
    reject(&mut game, action.clone());
    game.state.players[1].mana[5] = 1;

    let before = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    indexed
        .apply_index(Player::P1, indexed.revision(), index)
        .unwrap();
    act(&mut game, action.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    assert!(game.object_view(land).tapped);
    assert!(!game.object_view(aura).tapped);
    game.move_object(aura, Zone::Graveyard);
    put(&mut game, Player::P1, "Savannah Lions", Zone::Battlefield);
    settle(&mut game);
    assert_eq!(stats(&game, opposing), (4, 4));
    assert_eq!(stats(&game, ally), (2, 2));

    game.restore(&before).unwrap();
    game.move_object(aura, Zone::Graveyard);
    reject(&mut game, action);
}

const SUBTYPE_EQUIPMENT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedCharacteristics(
            &AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreatureSubtypes,
                creature_types: &["Spider", "Hero"],
                colors: &[],
                base: None,
            },
        )],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
        program: &[Instruction::AttachSource],
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn subtype_only_equipment_keeps_vehicle_type_and_detaches_when_crew_expires() {
    let equipment = definition("Short Bow");
    let _rules = fixture_rules::activate(&[(equipment, &SUBTYPE_EQUIPMENT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let vehicle = put(&mut game, player, "Voyager Glidecar", Zone::Battlefield);
    let crew = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let equipment = spawn(&mut game, player, equipment, Zone::Battlefield);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let object = game.object_ref(crew);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    settle(&mut game);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(vehicle),
        },
    );
    pay(&mut game);
    settle(&mut game);
    let equipped = game.object_view(vehicle);
    assert_eq!(equipped.kinds, 17);
    for subtype in ["Vehicle", "Spider", "Hero"] {
        assert!(equipped.has_subtype(subtype));
    }
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(equipped.reference)
    );

    let mut animated = game.clone();
    animated.change_object_form(
        equipped.reference,
        AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Named(&["Construct"]),
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::Permanent,
        },
        characteristic_layers::AnimationTypeMode::AddCreature,
    );
    animated.begin_step(Step::End);
    animated.give_priority();
    pass_pair(&mut animated);
    let overlap = animated.object_view(vehicle);
    assert_eq!(overlap.kinds, 17);
    for subtype in ["Vehicle", "Construct", "Spider", "Hero"] {
        assert!(overlap.has_subtype(subtype), "missing {subtype}");
    }
    assert_eq!(
        animated.object_view(equipment).attached_to,
        Some(overlap.reference)
    );

    game.begin_step(Step::End);
    game.give_priority();
    pass_pair(&mut game);
    let after = game.object_view(vehicle);
    assert_eq!(after.reference, equipped.reference);
    assert_eq!(after.kinds, 16);
    assert!(after.has_subtype("Vehicle"));
    assert!(!after.has_subtype("Spider"));
    assert_eq!(game.object_view(equipment).attached_to, None);
}

const CHOSEN_WALKER_PROTECTION: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::ChosenPlaneswalkerHexproof],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ChosenPlaneswalkerDamageLoyaltyFloor],
        },
    ],
    extras: &rustmage_core::cards::authored::CardExtras {
        entry_choice: Some(EntryChoiceKind::PlaneswalkerType),
        ..rustmage_core::cards::authored::CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const WALKER_CREATURES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::LoyaltyPlaneswalkerCreature],
    }],
    ..CardRules::EMPTY
};

fn choose_walker_type(name: &str) -> Action {
    Action::ChooseEntryValue {
        value: EntryChoiceValue::PlaneswalkerType(PlaneswalkerType::from_name(name).unwrap()),
    }
}

#[test]
fn chosen_walker_protection_clamps_only_lethal_damage_loyalty_loss() {
    let protection = definition("Primeval Bounty");
    let _rules = fixture_rules::activate(&[(protection, &CHOSEN_WALKER_PROTECTION)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let walker = put(
            &mut game,
            player,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        let other = put(&mut game, player, "Chandra, Flameshaper", Zone::Battlefield);
        let enemy_walker = put(
            &mut game,
            opponent,
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        let blocker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let source = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
        let provider = spawn(&mut game, player, protection, Zone::Hand);
        for id in [walker, other, enemy_walker] {
            game.set_counters(id, Counters::of(CounterKind::Loyalty, 3));
        }
        assert!(game.keywords(source).contains(Keywords::LIFELINK));

        cast(&mut game, provider, None);
        pass_pair(&mut game);
        assert_eq!(game.state.pending, Pending::EntryValue { player });
        assert!(PlaneswalkerType::from_name("Bear").is_none());
        assert!(game.legal_actions().contains(&choose_walker_type("Comet")));
        let ajani = choose_walker_type("Ajani");
        let checkpoint = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == ajani)
            .unwrap();
        let mut indexed = game.clone();
        assert_eq!(game.apply(opponent, ajani.clone()), Err(Error::WrongActor));
        assert_eq!(game.snapshot(), checkpoint);
        act(&mut game, ajani.clone());
        indexed.apply_index(player, revision, index).unwrap();
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.keywords(walker).contains(Keywords::HEXPROOF));
        assert!(!game.keywords(other).contains(Keywords::HEXPROOF));
        assert!(!game.keywords(enemy_walker).contains(Keywords::HEXPROOF));

        let mut targeting = game.clone();
        let burn = put(&mut targeting, opponent, "Shock", Zone::Hand);
        act(&mut targeting, Action::Pass);
        act(&mut targeting, Action::AnnounceCast { card: burn });
        reject(
            &mut targeting,
            Action::ChooseTarget {
                target: Target::Card(walker),
            },
        );
        assert!(targeting.legal_actions().contains(&Action::ChooseTarget {
            target: Target::Card(other),
        }));

        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, choose_walker_type("Chandra"));
        assert!(!indexed.keywords(walker).contains(Keywords::HEXPROOF));
        assert!(indexed.keywords(other).contains(Keywords::HEXPROOF));

        let hit = |game: &Game, target, amount| DamageEvent {
            source: game.damage_source(source),
            target: Target::Card(target),
            amount,
            combat: true,
            preventable: true,
        };
        let damage = [
            hit(&game, blocker, 2),
            hit(&game, walker, 5),
            hit(&game, other, 1),
        ];
        game.apply_damage_batch(&damage);
        game.state_based_actions();
        assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
        assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
        assert_eq!(game.counter_count(other, CounterKind::Loyalty), 2);
        assert_eq!(game.state.players[opponent.index()].life, 28);

        let hit_walker = hit(&game, walker, 1);
        game.apply_damage_batch(&[hit_walker]);
        game.state_based_actions();
        assert_eq!(game.object_view(walker).zone, Zone::Graveyard);

        // A loyalty payment or other ordinary counter removal can remove the final counter.
        indexed.pay_counters(other, &Counters::of(CounterKind::Loyalty, 3));
        indexed.state_based_actions();
        assert_eq!(indexed.object_view(other).zone, Zone::Graveyard);
    }
}

#[test]
fn loyalty_creature_layer_tracks_counters_and_preserves_later_grants() {
    let converter = definition("Doubling Season");
    let _rules = fixture_rules::activate(&[(converter, &WALKER_CREATURES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let earlier = put(
        &mut game,
        player.other(),
        "Chandra, Flameshaper",
        Zone::Battlefield,
    );
    game.set_counters(earlier, Counters::of(CounterKind::Loyalty, 3));
    game.state.objects[earlier as usize].gained_keywords = Keywords::FLYING;
    assert!(game.keywords(earlier).contains(Keywords::FLYING));
    let provider = spawn(&mut game, player, converter, Zone::Hand);
    cast(&mut game, provider, None);
    settle(&mut game);
    assert_eq!(stats(&game, earlier), (3, 3));
    assert!(!game.keywords(earlier).contains(Keywords::FLYING));

    let walker = put(&mut game, player, "Ajani, Caller of the Pride", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    let starting = game.object_view(walker);
    assert_eq!(starting.kinds, 1);
    assert!(starting.is_legendary());
    assert!(!starting.has_subtype("Ajani"));
    assert_eq!(starting.counters.loyalty, 4);
    assert_eq!(stats(&game, walker), (4, 4));
    assert!(!game.printed_abilities_available(walker));

    let pump = put(&mut game, player, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, pump, Some(Target::Card(walker)));
    settle(&mut game);
    assert!(game.keywords(walker).contains(Keywords::HEXPROOF));
    let source = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let damage = DamageEvent {
        source: game.damage_source(source),
        target: Target::Card(walker),
        amount: 2,
        combat: false,
        preventable: true,
    };
    game.apply_damage_batch(&[damage]);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(game.state.objects[walker as usize].damage, 2);
    assert_eq!(stats(&game, walker), (5, 5));

    game.pay_counters(walker, &Counters::of(CounterKind::Loyalty, 1));
    assert_eq!(stats(&game, walker), (4, 4));
    game.pay_counters(walker, &Counters::of(CounterKind::Loyalty, 3));
    assert_ne!(game.object_view(walker).kinds & 64, 0);
    game.state_based_actions();
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
}

#[test]
fn changing_an_attacked_walker_to_a_creature_removes_its_defending_role() {
    let converter = definition("Doubling Season");
    let _rules = fixture_rules::activate(&[(converter, &WALKER_CREATURES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut game,
        player.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.set_counters(walker, Counters::of(CounterKind::Loyalty, 4));
    let provider = spawn(&mut game, player, converter, Zone::Hand);
    // Reserve a real funding source for the post-declaration instant-speed cast.
    for _ in 0..5 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }

    pass_pair(&mut game);
    pass_pair(&mut game);
    let defender = game.object_ref(walker);
    act(
        &mut game,
        Action::AttackPlaneswalker {
            card: attacker,
            defender,
        },
    );
    act(&mut game, Action::FinishAttackers);
    for _ in 0..5 {
        choose(&mut game, |action| matches!(action, Action::TapMana { .. }));
    }
    cast(&mut game, provider, None);
    settle(&mut game);
    assert_eq!(game.object_view(walker).kinds, 1);
    assert_eq!(game.state.attackers.len(), 1);
    assert_eq!(game.state.attackers[0].defender, None);
    game.move_object(provider, Zone::Graveyard);
    game.state_based_actions();
    assert_ne!(game.object_view(walker).kinds & 64, 0);
    assert!(game.printed_abilities_available(walker));
    assert_eq!(game.state.attackers[0].defender, None);
}

#[test]
fn a_source_type_addition_is_battlefield_only_and_keeps_attached_land_mana_available() {
    use rustmage_core::engine::ability_world::CharacteristicWorld;
    use rustmage_core::engine::funding::{FundingGoal, FundingState};

    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        keywords: Keywords::HASTE,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::SourceAdditionalCardTypes(2)],
        }],
        activated: &[ActivatedAbility {
            exhaust: false,
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 1, 0, 0, 0, 0,
            ]))],
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(definition("Gingerbrute"), &SOURCE)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Gingerbrute", Zone::Hand);
    let aura = put(&mut game, player, "Buried in the Garden", Zone::Hand);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert_eq!(game.object_view(source).kinds, 17);

    let goal = FundingGoal {
        actor: player,
        required: [0; 6],
        generic: 0,
        reserve: None,
        source: None,
    };
    let funding = FundingState::from_game(&game, &goal);
    let mut projected = Vec::new();
    funding.visit_entry_moves(
        vec![game.entry_move(source, Zone::Battlefield, false)],
        true,
        None,
        &mut |next| {
            projected.push(CharacteristicWorld::kinds(next, source));
            false
        },
    );
    assert_eq!(projected, [19]);
    cast(&mut game, source, None);
    assert_eq!(game.object_view(source).kinds, 17);
    settle(&mut game);
    assert_eq!(game.object_view(source).kinds, 19);
    assert_eq!(stats(&game, source), (2, 2));

    cast(&mut game, aura, Some(Target::Card(source)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(victim),
        },
    );
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(source))
    );
    game.state.players[player.index()].mana = [0; 6];
    choose(
        &mut game,
        |a| matches!(a, Action::ActivateMana { card, .. } if *card == source),
    );
    if game.legal_actions().contains(&Action::ChooseMana {
        production: [0, 0, 0, 1, 0, 0],
    }) {
        act(
            &mut game,
            Action::ChooseMana {
                production: [0, 0, 0, 1, 0, 0],
            },
        );
    }
    assert_eq!(
        game.state.players[player.index()].mana.iter().sum::<u32>(),
        2
    );
    assert!(game.state.players[player.index()].mana[1] >= 1);

    game.move_object(source, Zone::Graveyard);
    assert_eq!(game.object_view(source).kinds, 17);
}
