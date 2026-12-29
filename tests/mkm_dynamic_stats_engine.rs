use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const RECIPIENT_STAT: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ScalingModifier(
            ScalingModifier::from_recipient(StatValue::GRAVEYARD_CARDS, -1, 0),
        )],
    }],
    ..CardRules::EMPTY
};

const BASE_AND_DEFENDER: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreatureSubtypes,
                creature_types: &[],
                colors: &[],
                base: Some((0, 2)),
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentKeywords(Keywords::DEFENDER),
        ],
    }],
    ..RECIPIENT_STAT
};
const TYPE_AND_BASE: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedCharacteristics(&AttachedCharacteristics {
                name: None,
                form: PermanentForm::AddCreatureSubtypes,
                creature_types: &["Wombat"],
                colors: &[],
                base: Some((0, 2)),
            }),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentKeywords(Keywords::DEFENDER),
        ],
    }],
    ..RECIPIENT_STAT
};
const BLANK_PERMANENT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::permanent(
            PERMANENT_KINDS,
            TargetRelation::Any,
        ))),
        &[Instruction::RemoveTargetAbilitiesUntilEndOfTurn],
    ),
    ..CardRules::EMPTY
};

#[test]
fn attachment_base_stats_follow_the_same_static_groups_layer_six_availability() {
    let _rules = fixture_rules::activate(&[
        (Card::from_name("Pacifism").unwrap(), &BASE_AND_DEFENDER),
        (
            Card::from_name("Witness Protection").unwrap(),
            &TYPE_AND_BASE,
        ),
        (Card::from_name("Opt").unwrap(), &BLANK_PERMANENT),
    ]);
    let player = Player::P0;
    for (aura_name, started_earlier) in [("Pacifism", false), ("Witness Protection", true)] {
        let mut game = scenario(player);
        let recipient = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        let aura = put(&mut game, player, aura_name, Zone::Hand);
        let blank = put(&mut game, player, "Opt", Zone::Hand);
        game.add_counter(recipient, CounterKind::PlusOne, 1);
        cast(&mut game, aura, Some(Target::Card(recipient)));
        settle(&mut game);
        assert_eq!(stats(&game, recipient), (1, 3));
        assert!(game.keywords(recipient).contains(Keywords::DEFENDER));
        reject(&mut game, Action::TapMana { card: recipient });

        cast(&mut game, blank, Some(Target::Card(aura)));
        // Observe inside resolution, before state-based actions check the blanked Aura.
        game.resolve_top();
        let removal = game
            .state
            .roles
            .as_ref()
            .unwrap()
            .source_linked_effects
            .iter()
            .find(|row| row.recipient == game.object_ref(aura));
        assert_eq!(
            removal.map(|row| row.kind),
            Some(SourceLinkedEffectKind::RemoveAbilitiesUntilEndOfTurn),
            "ability removal must follow {aura_name}",
        );
        assert!(
            !game.printed_abilities_available(aura),
            "{aura_name} at {:?}",
            game.state.step
        );
        assert_eq!(
            game.object_view(aura).attached_to,
            Some(game.object_ref(recipient))
        );
        assert_eq!(
            stats(&game, recipient),
            if started_earlier { (1, 3) } else { (2, 2) }
        );
        assert_eq!(
            game.keywords(recipient).contains(Keywords::DEFENDER),
            started_earlier
        );
        assert_eq!(
            game.legal_actions()
                .contains(&Action::TapMana { card: recipient }),
            !started_earlier
        );
        game.state_based_actions();
        assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
        assert_eq!(stats(&game, recipient), (2, 2));
        assert!(!game.keywords(recipient).contains(Keywords::DEFENDER));
    }
}

const ENTRANT_THRESHOLD: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_CREATURE_ENTERS,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::EnteringPower,
                minimum: 3,
                skip: 2,
            },
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::put_counters(Subject::Event, CounterKind::PlusOne, 2),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn printed_type_changes_keep_only_the_rest_of_that_same_ability() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &BLANK_PERMANENT)]);
    let p = Player::P0;
    for (name, target, bonus, keyword, same_ability) in [
        ("Wind Zendikon", "Forest", (2, 2), Keywords::FLYING, true),
        (
            "Guardian Zendikon",
            "Forest",
            (2, 6),
            Keywords::DEFENDER,
            true,
        ),
        (
            "Crusher Zendikon",
            "Forest",
            (4, 2),
            Keywords::TRAMPLE,
            true,
        ),
        ("Call to Serve", "Bear Cub", (3, 4), Keywords::FLYING, true),
        (
            "Aerial Modification",
            "Cultivator's Caravan",
            (7, 7),
            Keywords::FLYING,
            false,
        ),
        (
            "Siege Modification",
            "Cultivator's Caravan",
            (8, 5),
            Keywords::FIRST_STRIKE,
            false,
        ),
    ] {
        let mut game = scenario(p);
        let recipient = put(&mut game, p, target, Zone::Battlefield);
        let aura = put(&mut game, p, name, Zone::Hand);
        let blank = put(&mut game, p, "Opt", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(recipient)));
        settle(&mut game);
        assert_eq!(stats(&game, recipient), bonus, "{name}");
        assert!(game.keywords(recipient).contains(keyword), "{name}");

        // A later removal from the recipient still wins in layer six.
        let mut stripped = game.clone();
        cast(&mut stripped, blank, Some(Target::Card(recipient)));
        settle(&mut stripped);
        assert_eq!(stats(&stripped, recipient), bonus, "{name}");
        assert!(!stripped.keywords(recipient).contains(keyword), "{name}");

        // Observe before state-based actions detach the Aura without enchant.
        cast(&mut game, blank, Some(Target::Card(aura)));
        game.resolve_top();
        assert!(!game.printed_abilities_available(aura), "{name}");
        assert!(game.is_creature(recipient), "{name}");
        assert_eq!(
            game.keywords(recipient).contains(keyword),
            same_ability,
            "{name}"
        );
        assert_eq!(
            stats(&game, recipient),
            if same_ability { bonus } else { (5, 5) },
            "{name}"
        );
        game.state_based_actions();
        assert_eq!(game.object_view(aura).zone, Zone::Graveyard, "{name}");
        assert_eq!(game.is_creature(recipient), target == "Bear Cub", "{name}");
    }
}

#[test]
fn equipment_that_sets_all_creature_types_keeps_its_linked_bonus() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &BLANK_PERMANENT)]);
    let p = Player::P0;
    for (name, before, after) in [
        ("Amorphous Axe", (5, 2), (5, 2)),
        ("Runed Stalactite", (3, 3), (3, 3)),
        ("Vulshok Morningstar", (4, 4), (2, 2)),
    ] {
        let mut game = scenario(p);
        let creature = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let gear = put(&mut game, p, name, Zone::Battlefield);
        let blank = put(&mut game, p, "Opt", Zone::Hand);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: gear,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, creature), before, "{name}");
        cast(&mut game, blank, Some(Target::Card(gear)));
        settle(&mut game);
        assert!(!game.printed_abilities_available(gear));
        assert_eq!(game.has_subtype(creature, "Elf"), before == after, "{name}");
        assert_eq!(stats(&game, creature), after, "{name}");
    }
}

#[test]
fn attachment_scaling_follows_the_attached_creatures_current_controller() {
    let _rules =
        fixture_rules::activate(&[(Card::from_name("Pacifism").unwrap(), &RECIPIENT_STAT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let own_card = put(&mut game, p, "Forest", Zone::Graveyard);
    let opposite_card = put(&mut game, p.other(), "Forest", Zone::Graveyard);
    put(&mut game, p.other(), "Forest", Zone::Graveyard);
    let creature = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let aura = put(&mut game, p, "Pacifism", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (0, 2));
    game.move_object(opposite_card, Zone::Exile);
    assert_eq!(stats(&game, creature), (1, 2));
    put(&mut game, p.other(), "Forest", Zone::Graveyard);
    put(&mut game, p.other(), "Forest", Zone::Graveyard);
    assert_eq!(stats(&game, creature), (-1, 2));
    game.change_controller(game.object_ref(creature), p);
    assert_eq!(stats(&game, creature), (1, 2));
    game.move_object(own_card, Zone::Hand);
    assert_eq!(stats(&game, creature), (2, 2));
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(creature))
    );
}

#[test]
fn exact_entrant_threshold_uses_live_power_or_departure_power() {
    let _rules = fixture_rules::activate(&[(
        Card::from_name("Impact Tremors").unwrap(),
        &ENTRANT_THRESHOLD,
    )]);
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Impact Tremors", Zone::Battlefield);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, creature, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.on_battlefield(creature));
    assert_eq!(game.state.stack.len(), 1);

    let mut small = game.clone();
    settle(&mut small);
    assert_eq!(small.counter_count(creature, CounterKind::PlusOne), 2);
    assert_eq!(small.state.players[p.index()].cards_drawn_this_turn, 0);

    game.add_counter(creature, CounterKind::PlusOne, 1);
    let mut big = game.clone();
    settle(&mut big);
    assert_eq!(big.counter_count(creature, CounterKind::PlusOne), 1);
    assert_eq!(big.state.players[p.index()].cards_drawn_this_turn, 1);

    game.move_object(creature, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
}

#[test]
fn entrant_power_uses_the_latest_accessible_incarnation_across_phasing_and_blink() {
    let definition = Card::from_name("Impact Tremors").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &ENTRANT_THRESHOLD)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let anthem = put(&mut game, player, "In the Trenches", Zone::Battlefield);
    let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, entrant, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let original = game.object_ref(entrant);
    assert_eq!(game.stats(entrant).power, 3);
    assert_eq!(game.state.stack.len(), 1);

    game.phase_out_batch(&[entrant]);
    game.move_object(anthem, Zone::Graveyard);
    assert_eq!(game.object_ref(entrant), original);
    assert_eq!(game.object_view(entrant).zone, Zone::PhasedOut);
    let saved = game.snapshot();
    game.phase_out_batch(&[entrant]);
    assert_eq!(game.snapshot(), saved);

    let mut still_phased = game.clone();
    settle(&mut still_phased);
    assert_eq!(
        still_phased.state.players[player.index()].cards_drawn_this_turn,
        1
    );

    let mut departed_while_phased = game.clone();
    departed_while_phased.move_object(entrant, Zone::Exile);
    assert_ne!(departed_while_phased.object_ref(entrant), original);
    assert_eq!(departed_while_phased.object_view(entrant).zone, Zone::Exile);
    settle(&mut departed_while_phased);
    assert_eq!(
        departed_while_phased.state.players[player.index()].cards_drawn_this_turn,
        1
    );

    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(entrant), original);
    assert!(game.on_battlefield(entrant));
    assert_eq!(game.stats(entrant).power, 2);
    assert_eq!(game.state.stack.len(), 1);

    let mut live = game.clone();
    settle(&mut live);
    assert_eq!(live.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(live.counter_count(entrant, CounterKind::PlusOne), 2);

    let mut phased_again = game.clone();
    phased_again.phase_out_batch(&[entrant]);
    settle(&mut phased_again);
    assert_eq!(
        phased_again.state.players[player.index()].cards_drawn_this_turn,
        0
    );

    game.move_object(entrant, Zone::Exile);
    game.move_object(anthem, Zone::Battlefield);
    game.move_object(entrant, Zone::Battlefield);
    let replacement = game.object_ref(entrant);
    assert_ne!(replacement, original);
    assert_eq!(game.stats(entrant).power, 3);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(game.state.stack[0].entering_object, Some(original));
    assert_eq!(game.state.stack[1].entering_object, Some(replacement));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 0);
}

const CREATURE_COLOR_SWEEP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[],
                effect: BattlefieldGroupEffect::Modify {
                    power: -1,
                    toughness: -1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            },
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::CREATURES,
                predicates: &[TargetPredicate::Colors(1 | 16)],
                effect: BattlefieldGroupEffect::Modify {
                    power: -2,
                    toughness: -2,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn colored_growth_freezes_the_live_union_once_for_each_matching_creature() {
    let card = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(card, &CREATURE_COLOR_SWEEP)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let green = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let white = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    let both = put(
        &mut game,
        opponent,
        "Trostani, Three Whispers",
        Zone::Battlefield,
    );
    let red = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let recolored = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let colorless = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let enchantment = put(&mut game, player, "Banishing Light", Zone::Battlefield);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    game.add_counter(green, CounterKind::PlusOne, 2);
    for creature in [recolored, colorless] {
        game.add_counter(creature, CounterKind::PlusOne, 1);
    }
    let add_green = CharacteristicAddition {
        card_types: 0,
        creature_types: &[],
        colors: 16,
        duration: AnimationDuration::Permanent,
    };
    cast(&mut game, spell, None);
    game.add_characteristics_to(&[game.object_ref(recolored)], add_green);
    settle(&mut game);
    for creature in [green, white, both, recolored, colorless] {
        assert_eq!(
            stats(&game, creature),
            (1, 1),
            "{}",
            game.object_view(creature).name
        );
    }
    assert_eq!(stats(&game, red), (2, 2));
    assert_eq!(
        game.state.objects[enchantment as usize].growth,
        Stats::default()
    );
    game.add_characteristics_to(&[game.object_ref(red)], add_green);
    assert_eq!(stats(&game, red), (2, 2));
    let late = put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    assert_eq!(stats(&game, late), (4, 4));

    game.finish_cleanup();
    for creature in [green, white, both, recolored, late] {
        assert_eq!(stats(&game, creature), (4, 4));
    }
    assert_eq!(stats(&game, red), (3, 3));
    assert_eq!(stats(&game, colorless), (2, 2));
}
