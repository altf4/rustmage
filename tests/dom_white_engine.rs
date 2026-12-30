use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

const CAST_SEQUENCE_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SpellTaxPerPriorCast],
    }],
    ..CardRules::EMPTY
};

#[test]
fn a_live_cast_tax_counts_completed_prior_spells_on_each_seat() {
    let sphere = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(sphere, &CAST_SEQUENCE_TAX)]);
    let mut game = scenario(P);

    for name in ["Grizzly Bears", "Hill Giant"] {
        let spell = put(&mut game, P, name, Zone::Hand);
        cast(&mut game, spell, None);
        settle(&mut game);
    }
    let provider = spawn(&mut game, P, sphere, Zone::Hand);
    cast(&mut game, provider, None);
    settle(&mut game);

    let creature = put(&mut game, P, "Bear Cub", Zone::Hand);
    let instant = put(&mut game, P.other(), "Shock", Zone::Hand);
    let creature_definition = game.object_view(creature).card;
    let instant_definition = game.object_view(instant).card;
    assert_eq!(game.spell_generic_tax(P, creature, creature_definition), 3);
    assert_eq!(
        game.spell_generic_tax(P.other(), instant, instant_definition),
        0
    );

    let second_provider = spawn(&mut game, P.other(), sphere, Zone::Battlefield);
    assert_eq!(game.spell_generic_tax(P, creature, creature_definition), 6);
    game.state.players[P.index()].mana = [0, 0, 0, 0, 1, 6];
    reject(&mut game, Action::AnnounceCast { card: creature });
    game.state.players[P.index()].mana[5] = 7;
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: creature })
    );

    let mut departure = game.clone();
    departure.move_object(second_provider, Zone::Graveyard);
    assert_eq!(
        departure.spell_generic_tax(P, creature, creature_definition),
        3
    );
    departure.begin_step(Step::Cleanup);
    departure.finish_cleanup();
    assert_eq!(
        departure.spell_generic_tax(P, creature, creature_definition),
        0
    );

    act(&mut game, Action::Pass);
    cast(&mut game, instant, Some(Target::Player(P)));
    settle(&mut game);
    let other_spell = put(&mut game, P.other(), "Shock", Zone::Hand);
    assert_eq!(
        game.spell_generic_tax(P.other(), other_spell, instant_definition),
        2
    );
    assert_eq!(game.spell_generic_tax(P, creature, creature_definition), 6);
}

const LEGENDARY_COLORS_SOURCE: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(
            ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor,
        )],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn legendary_mana_samples_colored_creatures_and_planeswalkers_and_can_yield_zero() {
    let mox = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(mox, &LEGENDARY_COLORS_SOURCE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, mox, Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];
    put(&mut game, P, "The Skullspore Nexus", Zone::Battlefield);
    put(&mut game, P, "Cloudkin Seer", Zone::Battlefield);
    put(
        &mut game,
        P.other(),
        "Nicol Bolas, Dragon-God",
        Zone::Battlefield,
    );

    let outputs = |game: &Game| {
        game.legal_actions()
            .into_iter()
            .filter_map(|action| match action {
                Action::ActivateMana {
                    card, production, ..
                } if card == source => Some(production),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(outputs(&game), vec![[0; 6]]);
    let mut zero = game.clone();
    choose(
        &mut zero,
        |action| matches!(action, Action::ActivateMana { card, .. } if *card == source),
    );
    assert_eq!(zero.state.players[P.index()].mana, [0; 6]);
    assert!(zero.object_view(source).tapped);

    let planeswalker = put(
        &mut game,
        P,
        "Ajani, Adversary of Tyrants",
        Zone::Battlefield,
    );
    let creature = put(
        &mut game,
        P,
        "Emmara, Soul of the Accord",
        Zone::Battlefield,
    );
    assert_eq!(outputs(&game), vec![[1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 1, 0]]);
    game.change_controller(game.object_ref(creature), P.other());
    assert_eq!(outputs(&game), vec![[1, 0, 0, 0, 0, 0]]);
    game.move_object(planeswalker, Zone::Graveyard);
    assert_eq!(outputs(&game), vec![[0; 6]]);
}

const SHIELD_PREVENTION: ReplacementSpec = ReplacementSpec::PreventDamageToEquippedCreature(2);
const EQUIPPED_DAMAGE_PREVENTION: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, SHIELD_PREVENTION)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn equipment_prevents_each_damage_event_and_the_recipient_orders_replacements() {
    let equipment = Card::from_name("Rogue's Gloves").unwrap();
    let _rules = fixture_rules::activate(&[(equipment, &EQUIPPED_DAMAGE_PREVENTION)]);
    let mut game = scenario(P.other());
    let bearer = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let shield = spawn(&mut game, P.other(), equipment, Zone::Battlefield);
    assert!(game.attach_equipment(game.object_ref(shield), game.object_ref(bearer)));

    let first = put(&mut game, P.other(), "Shock", Zone::Hand);
    cast(&mut game, first, Some(Target::Card(bearer)));
    settle(&mut game);
    assert_eq!(game.object_view(bearer).damage, 0);

    let tyrant = put(&mut game, P.other(), "Twinflame Tyrant", Zone::Battlefield);
    let next = put(&mut game, P.other(), "Shock", Zone::Hand);
    cast(&mut game, next, Some(Target::Card(bearer)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(P));
    let mut smaller = game.clone();
    for (state, chosen, damage) in [(&mut game, tyrant, 2), (&mut smaller, shield, 0)] {
        choose(state, |action| match action {
            Action::ChooseReplacement { source, .. } => source.card == chosen,
            _ => false,
        });
        settle(state);
        assert_eq!(state.object_view(bearer).damage, damage);
    }
    assert!(!game.object_view(shield).tapped);
}

const LIFE_AND_POWER_EXCHANGE: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ExchangeLifeWithSourcePower],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn activate_life_exchange(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
}

#[test]
fn life_power_exchange_preserves_modifiers_and_uses_the_ability_controllers_life() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &LIFE_AND_POWER_EXCHANGE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, definition, Zone::Battlefield);
    game.state.players[P.index()].life = 6;
    let leap = put(&mut game, P, "Mighty Leap", Zone::Hand);
    cast(&mut game, leap, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(stats(&game, source), (6, 6));

    activate_life_exchange(&mut game, source);
    let mut departed = game.clone();
    let murder = put(&mut departed, P.other(), "Murder", Zone::Hand);
    act(&mut departed, Action::Pass);
    cast(&mut departed, murder, Some(Target::Card(source)));
    settle(&mut departed);
    assert_eq!(departed.object_view(source).zone, Zone::Graveyard);
    assert_eq!(departed.state.players[P.index()].life, 6);

    game.change_controller(game.object_ref(source), P.other());
    settle(&mut game);
    assert_eq!(stats(&game, source), (8, 6));
    assert_eq!(game.state.players[P.index()].life, 6);
    assert_eq!(game.state.players[P.other().index()].life, 20);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, source), (6, 4));
}

#[test]
fn life_power_exchange_obeys_replacement_and_life_gain_prohibition() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &LIFE_AND_POWER_EXCHANGE)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, definition, Zone::Battlefield);
    put(&mut game, P, "Cleric Class", Zone::Battlefield);
    game.state.players[P.index()].life = 2;
    let mut prohibited = game.clone();
    let tibalt = put(
        &mut prohibited,
        P.other(),
        "Tibalt, Rakish Instigator",
        Zone::Battlefield,
    );
    prohibited.add_counter(tibalt, CounterKind::Loyalty, 5);
    activate_life_exchange(&mut prohibited, source);
    settle(&mut prohibited);
    assert_eq!(prohibited.state.players[P.index()].life, 2);
    assert_eq!(stats(&prohibited, source), (4, 4));

    activate_life_exchange(&mut game, source);
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 5);
    assert_eq!(stats(&game, source), (2, 4));
}

const GREEN_THREE: Mana = [0, 0, 0, 0, 3, 0];
const GREEN_ONE: Mana = [0, 0, 0, 0, 1, 0];
const RED_THREE: Mana = [0, 0, 0, 3, 0, 0];

fn activate_output(game: &mut Game, source: CardId, output: Mana) {
    let action = game
        .legal_actions()
        .into_iter()
        .find(|action| match action {
            Action::TapMana { card } => *card == source,
            Action::ActivateMana {
                card, production, ..
            }
            | Action::AnnounceMana {
                card, production, ..
            } => *card == source && *production == output,
            _ => false,
        })
        .unwrap_or_else(|| {
            panic!(
                "missing mana activation for {:?} with {output:?}: {:?}",
                game.object_view(source).card,
                game.legal_actions(),
            )
        });
    let ordered = matches!(action, Action::AnnounceMana { .. });
    act(game, action);
    if ordered {
        pay(game);
    }
}

#[test]
fn mana_replacement_order_is_per_source_and_only_changes_land_ability_output() {
    let sphere = Card::from_name("Candy Trail").unwrap();
    const RULE: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LimitLandManaToOneColorless],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(sphere, &RULE)]);
    let mut game = scenario(P);
    let sphere = spawn(&mut game, P.other(), sphere, Zone::Battlefield);
    let lotus = put(&mut game, P, "Lotus Field", Zone::Battlefield);
    let nylea = put(&mut game, P, "Nyxbloom Ancient", Zone::Battlefield);
    let forest = put(&mut game, P, "Forest", Zone::Battlefield);
    let gilded = put(&mut game, P, "Gilded Lotus", Zone::Battlefield);
    game.state.players[P.index()].mana = [0; 6];

    let mut minimum = game.clone();
    let mut maximum = game.clone();
    for (chosen, amount, state) in [(nylea, 1, &mut minimum), (sphere, 3, &mut maximum)] {
        activate_output(state, lotus, GREEN_THREE);
        choose(state, |action| {
            matches!(action, Action::ChooseReplacement { source, .. }
            if source.card == chosen)
        });
        assert_eq!(state.state.pending, Pending::Priority);
        assert_eq!(state.state.players[P.index()].mana, [0, 0, 0, 0, 0, amount]);
        assert!(state.object_view(lotus).tapped);
    }
    let mut limited_capacity = game.clone();
    limited_capacity.state.players[P.index()].mana[5] = u32::MAX - 1;
    activate_output(&mut limited_capacity, lotus, GREEN_THREE);
    let cap = limited_capacity.object_ref(sphere);
    reject(
        &mut limited_capacity,
        Action::ChooseReplacement {
            source: cap,
            ability: 0,
        },
    );
    choose(
        &mut limited_capacity,
        |action| matches!(action, Action::ChooseReplacement { source, .. } if source.card == nylea),
    );
    assert_eq!(limited_capacity.state.players[P.index()].mana[5], u32::MAX);

    let mut with_triggered_mana = game.clone();
    put(
        &mut with_triggered_mana,
        P,
        "Nikya of the Old Ways",
        Zone::Battlefield,
    );
    with_triggered_mana.state.players[P.index()].mana[5] = u32::MAX - 3;
    activate_output(&mut with_triggered_mana, lotus, GREEN_THREE);
    let cap = with_triggered_mana.object_ref(sphere);
    reject(
        &mut with_triggered_mana,
        Action::ChooseReplacement {
            source: cap,
            ability: 0,
        },
    );
    choose(
        &mut with_triggered_mana,
        |action| matches!(action, Action::ChooseReplacement { source, .. } if source.card == nylea),
    );
    assert_eq!(
        with_triggered_mana.state.players[P.index()].mana[5],
        u32::MAX - 1
    );

    let mut funded_spell = game.clone();
    funded_spell.move_object(forest, Zone::Graveyard);
    funded_spell.move_object(gilded, Zone::Graveyard);
    funded_spell.state.players[P.index()].mana = GREEN_ONE;
    let creature = put(&mut funded_spell, P, "Centaur Courser", Zone::Hand);
    act(&mut funded_spell, Action::AnnounceCast { card: creature });
    activate_output(&mut funded_spell, lotus, GREEN_THREE);
    let factor = funded_spell.object_ref(nylea);
    reject(
        &mut funded_spell,
        Action::ChooseReplacement {
            source: factor,
            ability: 0,
        },
    );
    choose(
        &mut funded_spell,
        |action| matches!(action, Action::ChooseReplacement { source, .. } if source.card == sphere),
    );
    pay(&mut funded_spell);
    settle(&mut funded_spell);
    assert_eq!(funded_spell.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(funded_spell.state.players[P.index()].mana[5], 1);

    let mut ordinary = game.clone();
    activate_output(&mut ordinary, forest, GREEN_ONE);
    assert_eq!(ordinary.state.pending, Pending::Priority);
    assert_eq!(ordinary.state.players[P.index()].mana, [0, 0, 0, 0, 0, 1]);
    activate_output(&mut game, gilded, RED_THREE);
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[P.index()].mana, [0, 0, 0, 9, 0, 0]);
}

const ANY_TARGET: TargetPlan = TargetPlan::Groups(&[TargetSpec::one(TargetRule::Any)]);
const CAPPED_PREVENTION: CardRules = CardRules {
    effect: Effect::Spell(
        ANY_TARGET,
        &[
            Instruction::PreventChosenSourceDamageToTarget {
                group: 0,
                amount: 3,
            },
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
const REPEATED_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility {
        targets: ANY_TARGET,
        program: &[Instruction::damage(2)],
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn aim_dealer(game: &mut Game, source: CardId, target: Target) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(game, Action::ChooseTarget { target });
    pay(game);
    settle(game);
}

#[test]
fn chosen_source_shield_shares_a_cap_across_matching_damage_and_keeps_life_separate() {
    let healing = Card::from_name("Opt").unwrap();
    let dealer = Card::from_name("Hill Giant").unwrap();
    let _rules =
        fixture_rules::activate(&[(healing, &CAPPED_PREVENTION), (dealer, &REPEATED_DAMAGE)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, healing, Zone::Hand);
    let source = spawn(&mut game, P, dealer, Zone::Battlefield);
    let other_source = spawn(&mut game, P, dealer, Zone::Battlefield);
    let recipient = spawn(&mut game, P, dealer, Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let recipient_ref = game.object_ref(recipient);
    cast(&mut game, spell, Some(Target::Card(recipient)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    let choice = game.observe(P).damage_source_choice.unwrap();
    assert_eq!(choice.limit.unwrap().recipient.object, Some(recipient_ref));
    assert!(choice.candidates.contains(&source_ref));
    assert!(game.observe(P.other()).damage_source_choice.is_none());
    let mut stale_branch = game.clone();
    stale_branch.move_object(source, Zone::Hand);
    stale_branch.move_object(source, Zone::Battlefield);
    reject(
        &mut game,
        Action::ChooseDamageSource {
            source: stale_branch.object_ref(source),
        },
    );
    act(&mut game, Action::ChooseDamageSource { source: source_ref });
    settle(&mut game);
    assert_eq!(game.state.players[P.index()].life, 23);

    aim_dealer(&mut game, other_source, Target::Card(recipient));
    assert_eq!(game.object_view(recipient).damage, 2);
    aim_dealer(&mut game, source, Target::Player(P.other()));
    assert_eq!(game.state.players[P.other().index()].life, 18);
    aim_dealer(&mut game, source, Target::Card(recipient));
    assert_eq!(game.object_view(recipient).damage, 2);
    assert_eq!(
        game.observe(P).chosen_source_shields.unwrap()[0]
            .limit
            .unwrap()
            .remaining,
        1
    );

    let mut new_recipient = game.clone();
    new_recipient.move_object(recipient, Zone::Hand);
    new_recipient.move_object(recipient, Zone::Battlefield);
    assert_ne!(new_recipient.object_ref(recipient), recipient_ref);
    aim_dealer(&mut new_recipient, source, Target::Card(recipient));
    assert_eq!(new_recipient.object_view(recipient).damage, 2);
    assert!(new_recipient.observe(P).chosen_source_shields.is_some());

    aim_dealer(&mut game, source, Target::Card(recipient));
    assert_eq!(game.object_view(recipient).damage, 3);
    assert!(game.observe(P).chosen_source_shields.is_none());
    aim_dealer(&mut game, source, Target::Card(recipient));
    assert_eq!(game.object_view(recipient).damage, 5);
}

const ENTRY_CHOSEN_DEFENDER: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::OtherControlledCreature),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantEntryChosenPermanentKeywords(
            Keywords::INDESTRUCTIBLE,
        )],
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn sacrificed_source_grants_keywords_to_the_exact_entry_chosen_object() {
    let guard_type = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(guard_type, &ENTRY_CHOSEN_DEFENDER)]);
    let mut game = scenario(P);
    let guard = spawn(&mut game, P, guard_type, Zone::Hand);
    let recipient = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, P, "Hill Giant", Zone::Battlefield);
    let recipient_ref = game.object_ref(recipient);

    cast(&mut game, guard, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::Object(recipient_ref),
        },
    );
    settle(&mut game);

    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, ability: 0, target: None, .. } if *card == guard),
    );
    assert_eq!(game.object_view(guard).zone, Zone::Graveyard);
    let mut changed = game.clone();
    changed.change_controller(recipient_ref, P.other());
    settle(&mut changed);
    assert!(
        changed
            .object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    assert!(
        !changed
            .object_view(other)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    changed.begin_step(Step::Cleanup);
    changed.finish_cleanup();
    assert!(
        !changed
            .object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );

    game.move_object(recipient, Zone::Hand);
    game.move_object(recipient, Zone::Battlefield);
    assert_ne!(game.object_ref(recipient), recipient_ref);
    settle(&mut game);
    assert!(
        !game
            .object_view(recipient)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

const EXILE_COUNTERED_REMAINDER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::OpponentChoosesRevealedTopTwo(
            CounterKind::Silver,
        )],
    ),
    ..CardRules::EMPTY
};
const RETURN_COUNTERED_CARD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnedCounteredExileToHand(
            CounterKind::Silver,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opponent_chooses_between_two_public_cards_and_the_other_gets_a_silver_counter() {
    let plus = Card::from_name("Opt").unwrap();
    let minus = Card::from_name("Consider").unwrap();
    let _rules = fixture_rules::activate(&[
        (plus, &EXILE_COUNTERED_REMAINDER),
        (minus, &RETURN_COUNTERED_CARD),
    ]);
    let mut game = scenario(P);
    let reveal_spell = spawn(&mut game, P, plus, Zone::Hand);
    let return_spell = spawn(&mut game, P, minus, Zone::Hand);
    let first = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let second = put(&mut game, P, "Hill Giant", Zone::Library);
    let other_owner = put(&mut game, P.other(), "Mountain", Zone::Exile);
    let outsider = put(&mut game, P, "Swamp", Zone::Exile);
    game.add_counter(other_owner, CounterKind::Silver, 1);
    let mut singleton = game.clone();
    let former_library = singleton.state.players[P.index()].library.clone();
    for card in former_library.into_iter().filter(|&id| id != first) {
        singleton.move_object(card, Zone::Graveyard);
    }
    cast(&mut singleton, reveal_spell, None);
    settle(&mut singleton);
    assert_eq!(singleton.object_view(first).zone, Zone::Hand);

    cast(&mut game, reveal_spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(P.other()));
    for viewer in [P, P.other()] {
        let view = game.observe(viewer).library_selection.unwrap();
        assert!(view.public && view.reveal);
        assert_eq!(
            view.remaining
                .iter()
                .map(|card| card.id)
                .collect::<Vec<_>>(),
            vec![second, first]
        );
    }
    reject(&mut game, Action::FinishLibrarySelection);
    act(&mut game, Action::SelectLibrary { card: second });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    assert!(game.state.known_hand.contains(&game.object_ref(second)));
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.counter_count(first, CounterKind::Silver), 1);
    assert_eq!(game.counter_count(second, CounterKind::Silver), 0);

    game.add_counter(outsider, CounterKind::Silver, 1);
    cast(&mut game, return_spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let ineligible = game.object_ref(other_owner);
    let selected = game.object_ref(outsider);
    let choice = game.observe(P).effect_choice.unwrap();
    assert!(choice.candidates.contains(&selected));
    assert!(choice.candidates.contains(&game.object_ref(first)));
    assert!(!choice.candidates.contains(&ineligible));
    reject(&mut game, Action::FinishEffectChoice);
    reject(&mut game, Action::ChooseEffectObject { object: ineligible });
    act(&mut game, Action::ChooseEffectObject { object: selected });
    settle(&mut game);
    assert_eq!(game.object_view(outsider).zone, Zone::Hand);
    assert_eq!(game.counter_count(outsider, CounterKind::Silver), 0);
    assert_eq!(game.counter_count(first, CounterKind::Silver), 1);
}

const EQUIPPED_COPY: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateNonlegendaryEquippedCopyWithKeywords(
            Keywords::HASTE,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn equipment_copy_uses_live_or_departed_bearer_and_grants_noncopiable_haste() {
    let helm = Card::from_name("Short Sword").unwrap();
    let _rules = fixture_rules::activate(&[(helm, &EQUIPPED_COPY)]);
    let mut game = scenario(P);
    let equipment = spawn(&mut game, P, helm, Zone::Battlefield);
    let bearer = put(
        &mut game,
        P,
        "Krenko, Tin Street Kingpin",
        Zone::Battlefield,
    );
    let other = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let equipment_ref = game.object_ref(equipment);
    let bearer_ref = game.object_ref(bearer);
    let other_ref = game.object_ref(other);
    assert!(game.attach_equipment(equipment_ref, bearer_ref));
    game.add_counter(bearer, CounterKind::PlusOne, 3);
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);

    let token = |game: &Game| {
        (0..game.state.objects.len() as CardId)
            .map(|id| game.object_view(id))
            .find(|object| object.zone == Zone::Battlefield && object.is_token())
    };
    let mut only_creature_leaves = game.clone();
    only_creature_leaves.move_object(bearer, Zone::Graveyard);
    settle(&mut only_creature_leaves);
    assert!(token(&only_creature_leaves).is_none());

    let mut reassigned = game.clone();
    assert!(reassigned.attach_equipment(equipment_ref, other_ref));
    settle(&mut reassigned);
    let copy = token(&reassigned).unwrap();
    assert_eq!(copy.card, reassigned.object_view(other).card);

    let mut both_depart = game.clone();
    both_depart.move_object(bearer, Zone::Graveyard);
    both_depart.move_object(equipment, Zone::Graveyard);
    settle(&mut both_depart);
    let copy = token(&both_depart).unwrap();
    assert_eq!(copy.card, both_depart.object_view(bearer).card);
    assert!(!copy.is_legendary());
    assert_eq!(both_depart.counter_count(copy.id, CounterKind::PlusOne), 0);
    assert!(copy.keywords.contains(Keywords::HASTE));
    let recipe = both_depart.copiable_recipe(copy.reference);
    assert!(!recipe.overrides.unwrap().keywords.contains(Keywords::HASTE));
    assert_eq!(recipe.overrides.unwrap().legendary, Some(false));
    both_depart.begin_step(Step::Cleanup);
    both_depart.finish_cleanup();
    assert!(
        both_depart
            .object_view(copy.id)
            .keywords
            .contains(Keywords::HASTE)
    );

    game.move_object(equipment, Zone::Graveyard);
    game.move_object(bearer, Zone::Graveyard);
    settle(&mut game);
    assert!(token(&game).is_some());
}

#[test]
fn land_replacement_menu_shares_provider_work_and_folds_the_last_multiplier_group() {
    let sphere = Card::from_name("Candy Trail").unwrap();
    const LIMIT: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LimitLandManaToOneColorless],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(sphere, &LIMIT)]);
    let mut game = scenario(P);
    game.state.players[P.index()].mana = [0; 6];
    let provider = spawn(&mut game, P.other(), sphere, Zone::Battlefield);
    let land = put(&mut game, P, "Lotus Field", Zone::Battlefield);
    for _ in 0..18 {
        put(&mut game, P, "Nyxbloom Ancient", Zone::Battlefield);
    }
    let mut wide = game.clone();
    for _ in 0..48 {
        spawn(&mut wide, P.other(), sphere, Zone::Battlefield);
    }
    activate_output(&mut wide, land, GREEN_THREE);
    Game::limit_next_legality_check(960);
    let count = wide.check_work(|| {
        let mut count = 0;
        wide.visit_tap_production_replacements(&mut |_| {
            count += 1;
            false
        });
        count
    });
    assert_eq!(count, Some(67));

    activate_output(&mut game, land, GREEN_THREE);
    choose(
        &mut game,
        |action| matches!(action, Action::ChooseReplacement { source, .. } if source.card == provider),
    );
    assert_eq!(game.state.pending, Pending::Priority);
    assert_eq!(game.state.players[P.index()].mana[5], 3u32.pow(18));
}

const TARGET_LIFE_AND_TOUGHNESS_EXCHANGE: CardRules = CardRules {
    effect: Effect::Creature(0, 13),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
        program: &[Instruction::ExchangeTargetLifeWithSourceToughness],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn target_life_exchange(game: &mut Game, source: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        game,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(P.other()),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn targeted_life_toughness_exchange_uses_exact_live_source_and_preserves_modifiers() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &TARGET_LIFE_AND_TOUGHNESS_EXCHANGE)]);
    let opponent = P.other();
    let mut game = scenario(P);
    let source = spawn(&mut game, P, definition, Zone::Battlefield);
    let gain = put(&mut game, opponent, "Cleric Class", Zone::Battlefield);
    game.add_counter(source, CounterKind::PlusOne, 1);
    game.state.players[opponent.index()].life = 7;
    assert_eq!(stats(&game, source), (1, 14));

    target_life_exchange(&mut game, source);
    let mut departed = game.clone();
    departed.move_object(source, Zone::Exile);
    settle(&mut departed);
    assert_eq!(departed.state.players[opponent.index()].life, 7);

    let mut prohibited = game.clone();
    let tibalt = put(
        &mut prohibited,
        P,
        "Tibalt, Rakish Instigator",
        Zone::Battlefield,
    );
    prohibited.add_counter(tibalt, CounterKind::Loyalty, 5);
    settle(&mut prohibited);
    assert_eq!(prohibited.state.players[opponent.index()].life, 7);
    assert_eq!(stats(&prohibited, source), (1, 14));

    let exact = game.object_ref(source);
    game.change_controller(exact, opponent);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 15);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(stats(&game, source), (1, 8));
    assert!(game.object_view(source).tapped);
    game.move_object(gain, Zone::Graveyard);
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    assert_ne!(game.object_ref(source), exact);
    assert_eq!(stats(&game, source), (0, 13));
}

#[test]
fn targeted_life_toughness_exchange_applies_life_loss_and_equal_value_base_setting() {
    let definition = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &TARGET_LIFE_AND_TOUGHNESS_EXCHANGE)]);
    let opponent = P.other();
    for (life, final_life, toughness) in [(19, 9, 20), (14, 14, 15)] {
        let mut game = scenario(P);
        let source = spawn(&mut game, P, definition, Zone::Battlefield);
        put(&mut game, P, "Bloodletter of Aclazotz", Zone::Battlefield);
        game.add_counter(source, CounterKind::PlusOne, 1);
        game.state.players[opponent.index()].life = life;
        target_life_exchange(&mut game, source);
        settle(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, final_life);
        assert_eq!(stats(&game, source), (1, toughness));
    }
}
