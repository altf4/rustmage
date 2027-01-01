//! Shared catalogue and cost invariants used by every set.
use rustmage as _;
use rustmage_core::cards::{
    authored::{CardExtras, CardRules},
    mana_symbols::phyrexian_payment_options,
    *,
};
use rustmage_core::{CardName, card_names};

#[test]
fn catalogue_and_fixture_extras_share_the_same_lookup() {
    let catalogue = generated::catalogue();
    assert_eq!(catalogue.rules.len(), catalogue.definitions.len());
    for (id, rules) in catalogue.rules.iter().enumerate() {
        let card = Card::test_index(id.try_into().unwrap());
        assert_eq!(card.has_convoke(), rules.extras.has_convoke);
        assert_eq!(card.has_improvise(), rules.extras.has_improvise);
        assert_eq!(card.aura(), rules.aura);
        assert_eq!(card.tiered_costs(), rules.mode_costs);
        assert!(std::ptr::eq(
            card.static_ability_groups(),
            rules.static_groups
        ));
    }
    let missing = Card::test_index(u16::MAX);
    assert!(!missing.has_convoke());
    assert!(!missing.has_improvise());
    assert!(missing.aura().is_none());
    assert!(missing.tiered_costs().is_none());
    assert!(missing.static_ability_groups().is_empty());
    let _fixture = fixture_rules::activate(&[(
        Card::Shock,
        &CardRules {
            extras: &CardExtras {
                has_convoke: true,
                has_improvise: true,
                ..CardExtras::EMPTY
            },
            ..CardRules::EMPTY
        },
    )]);
    assert!(Card::Shock.has_convoke());
    assert!(Card::Shock.has_improvise());
}

#[test]
fn permanent_spell_filter_excludes_lands_even_with_another_permanent_type() {
    for (name, matches) in [
        ("Invasion of Kaladesh", true),
        ("Boggart Mischief", true),
        ("Tarfire", false),
        ("Forest", false),
        ("Treasure Vault", false),
        ("Valgavoth's Lair", false),
    ] {
        assert_eq!(
            CastFilter::Permanent.matches(Card::from_name(name).unwrap()),
            matches,
            "{name}"
        );
    }
}

#[test]
fn genesis_wave_includes_battles_within_x_and_leaves_higher_costs_in_the_graveyard() {
    use crate::support::{act, pay, put, reject, scenario, settle};
    use rustmage_core::engine::{Action, Player, Zone};
    let p = Player::P0;
    let mut g = scenario(p);
    let below = put(&mut g, p, "Forest", Zone::Library);
    let expensive = put(&mut g, p, "Invasion of Zendikar", Zone::Library);
    let siege = put(&mut g, p, "Invasion of Kaladesh", Zone::Library);
    let spell = put(&mut g, p, "Genesis Wave", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let pick = Action::SelectLibrary { card: siege };
    assert!(g.legal_actions().contains(&pick));
    assert_eq!(
        g.observe(p.other())
            .library_selection
            .unwrap()
            .remaining
            .len(),
        2
    );
    reject(&mut g, Action::SelectLibrary { card: expensive });
    let mut declined = g.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    settle(&mut declined);
    assert_eq!(declined.object_view(siege).zone, Zone::Graveyard);
    act(&mut g, pick);
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert!(g.on_battlefield(siege));
    assert_eq!(g.counter_count(siege, CounterKind::Defense), 4);
    assert_eq!(g.object_view(siege).battle_protector, Some(p.other()));
    assert_eq!(g.controlled_token_ids(p).count(), 1);
    assert_eq!(g.object_view(expensive).zone, Zone::Graveyard);
    assert_eq!(g.top_library_card(p), Some(below));
}

#[test]
fn vaultborn_tyrant_applies_the_power_threshold_only_to_other_entrants() {
    use crate::support::{cast, put, scenario, settle};
    use rustmage_core::engine::{Player, Zone};
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..3 {
        put(&mut g, p.other(), "Waker of Waves", Zone::Battlefield);
    }
    for (name, power, draws) in [
        ("Vaultborn Tyrant", 3, 1),
        ("Colossal Dreadmaw", 3, 1),
        ("Waker of Waves", 4, 2),
    ] {
        let card = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(g.object_view(card).power, power);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, draws, "{name}");
        assert_eq!(g.state.players[0].life, 20 + i128::from(draws) * 3);
    }
    // One entry trigger and one separate death trigger.
    assert_eq!(
        Card::from_name("Vaultborn Tyrant")
            .unwrap()
            .triggers()
            .len(),
        2
    );
}

#[test]
fn identical_creature_bonuses_use_the_same_fragment_across_sets() {
    for family in [
        &[
            "Benalish Marshal",
            "Trostani Discordant",
            "Bard's Company",
            "Captain Jean-Luc Picard",
            "Maja, Bretagard Protector",
        ][..],
        &["Glorious Anthem", "Anthem of Champions", "The Immortal Sun"],
        &["Imperious Perfect", "Leaf-Crowned Visionary"],
    ] {
        let bonus = |name: &str| {
            Card::from_name(name)
                .unwrap()
                .static_ability_groups()
                .iter()
                .find_map(|group| match group.fragments {
                    [StaticAbilityFragment::CreatureGroupBonus { filters, stats }] => {
                        Some((*filters, *stats))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("expected a group bonus on {name}"))
        };
        let expected = bonus(family[0]);
        for &name in &family[1..] {
            assert_eq!(bonus(name), expected, "{name}");
        }
    }
}

#[test]
fn equivalent_live_keyword_grants_match_across_sets() {
    let grant = |name: &str| {
        Card::from_name(name)
            .unwrap()
            .static_ability_groups()
            .iter()
            .flat_map(|group| group.fragments)
            .find_map(|fragment| match fragment {
                StaticAbilityFragment::KeywordGrant(grant) => Some((*grant, false)),
                StaticAbilityFragment::StaticRuleGrant(grant) => Some((*grant, true)),
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing grant for {name}"))
    };
    for family in [
        &["Bearer of Glory", "Duelist of Deep Faith"][..],
        &["Freya Crescent", "Shuttle Ace"],
        &["Illusion Spinners", "Walking Skyscraper"],
        &[
            "Ghalta the Unstoppable",
            "Aggressive Mammoth",
            "Khenra Charioteer",
        ],
        &["Angrath, Captain of Chaos", "Goblin War Drums"],
        &["Vraska, Soul of Stone", "Command Subadjunct"],
        &[
            "Dream Prowler",
            "Yuan-Ti Malison",
            "Gutter Skulker // Gutter Shortcut",
        ],
        &["Palani's Hatcher", "Regisaur Alpha"],
        &[
            "Tannuk, Steadfast Second",
            "Purphoros, Bronze-Blooded",
            "Garna, the Bloodflame",
        ],
    ] {
        let expected = grant(family[0]);
        for &name in &family[1..] {
            assert_eq!(grant(name), expected, "{name}");
        }
    }
}

#[test]
fn public_filters_keep_numeric_player_relations() {
    for (filter, code) in [
        (BattlefieldFilter::ANY, -1),
        (BattlefieldFilter::YOURS, 0),
        (BattlefieldFilter::OPPONENTS, 1),
    ] {
        let recipients = LiveStatRecipients::Creatures {
            relation: filter.relation,
            other: false,
            enchanted_by_controller: false,
        };
        let public = serde_json::to_value(filter).unwrap();
        let live = serde_json::to_value(recipients).unwrap();
        assert_eq!(public["relation"], code);
        assert_eq!(live["Creatures"]["relation"], code);
    }
}

#[test]
fn mana_followups_accept_only_predictable_amounts() {
    let mana = Instruction::AddMana(ManaProduction::Fixed([1, 0, 0, 0, 0, 0]));
    for (fixed, calculated, expected) in [
        (
            const { Instruction::gain_life(2) },
            Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
            ManaFollowup::GainLife(2),
        ),
        (
            const { Instruction::damage_players(PlayerSet::Controller, 1) },
            Instruction::DamagePlayers(PlayerSet::Controller, AmountValue::ChosenX),
            ManaFollowup::DamageController(1),
        ),
        (
            const { Instruction::put_counters(Subject::Source, CounterKind::Charge, 1) },
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: AmountValue::ChosenX,
            },
            ManaFollowup::Place {
                kind: CounterKind::Charge,
                amount: 1,
            },
        ),
    ] {
        assert_eq!(ManaFollowup::from_program(&[mana, fixed]), Some(expected));
        assert_eq!(ManaFollowup::from_program(&[mana, calculated]), None);
        assert!(calculated.reads_amount(|value| value == AmountValue::ChosenX));
        assert!(!fixed.reads_amount(|value| value == AmountValue::ChosenX));
    }
}

#[test]
fn name_tables_keep_all_pinned_choices_in_order() {
    let catalogue = generated::catalogue();
    assert!(
        CardName::lands()
            .map(CardName::as_str)
            .eq(catalogue.land_names.lines())
    );
    assert!(
        CardName::all()
            .filter(|name| name.is_basic_land())
            .map(CardName::as_str)
            .eq(catalogue.basic_land_names.lines())
    );
    for row in catalogue.interchangeable_names.lines() {
        let (original, key) = row.split_once('\t').unwrap();
        assert_eq!(card_names::comparison_key(original), key);
    }
}

#[test]
fn absent_flashback_has_no_free_route() {
    assert_eq!(Card::Mountain.flashback_cost_options().next(), None);
    let card = Card::from_name("Twinned Vision").unwrap();
    let costs = card.flashback_cost_options().collect::<Vec<_>>();
    assert_eq!(costs.len(), 3);
    assert_eq!(Some(costs[0]), card.flashback_cost());
    assert_eq!(
        costs[1..],
        *authored::rules(card)
            .unwrap()
            .extras
            .flashback_cost_alternatives
    );
}

#[test]
fn malformed_alternative_cannot_discount_the_printed_price() {
    let _fixture = fixture_rules::activate(&[(
        Card::Shock,
        &CardRules {
            extras: &CardExtras {
                mana_alternative_replaces_additional: true,
                cost_alternatives: &[ManaCost::ZERO],
                ..CardExtras::EMPTY
            },
            ..CardRules::EMPTY
        },
    )]);
    assert_eq!(Card::Shock.mana_additional_alternative(), None);
}

#[test]
fn phyrexian_cost_requires_a_printed_primary_symbol() {
    let symbol = PhyrexianSymbol::Mono(ChoiceColor::Blue);
    assert!(phyrexian_payment_options(ManaCost::ZERO, [symbol]).is_empty());
}

#[test]
fn overflowing_hybrid_payment_preserves_the_other_options() {
    let base = ManaCost {
        colored: [1, u32::MAX, 0, 0, 0, 0],
        generic: 0,
    };
    let hybrid = PhyrexianSymbol::Hybrid {
        primary: ChoiceColor::White,
        secondary: ChoiceColor::Blue,
    };
    let mut discounted = base;
    discounted.colored[0] = 0;
    assert_eq!(
        phyrexian_payment_options(base, [hybrid]),
        [(base, 0), (discounted, 2)]
    );
}

#[test]
fn matching_printed_abilities_share_the_same_typed_rules_across_sets() {
    let card = |name| Card::from_name(name).unwrap();
    // Compare the complete ability, including targets and triggers. Other
    // abilities and their printed order can differ between the cards.
    for family in [
        &["Sejiri Steppe", "Midvast Protector"][..],
        &["Boarding Party", "Quandrix, the Proof", "Captured Sunlight"],
        &["Stormscale Scion", "Astral Steel", "Weather the Storm"],
        &[
            "Topiary Lecturer",
            "Ambitious Augmenter",
            "Textbook Tabulator",
        ],
        &["Armored Armadillo", "Cetacean Ops"],
        &[
            "Spectral Snatcher",
            "Maha, Its Feathers Night",
            "Forum Necroscribe",
            "Tragedy Feaster",
        ],
        &["Abuelo, Ancestral Echo", "Summon: Leviathan"],
        &["Spinewoods Armadillo", "Ancient Adamantoise"],
        &["Strife Scholar", "Gev, Scaled Scorch", "Hexing Squelcher"],
        &["Rimekin Recluse", "Matterbending Mage"],
        &["Elderfang Ritualist", "Morcant's Loyalist"],
        &[
            "Fireblade Charger",
            "Cacophony Scamp",
            "Balduvian Berserker",
            "Infernal Phantom",
            "Dreadhorde Butcher",
        ],
        &[
            "Conclave Mentor",
            "Packsong Pup",
            "Willow Geist",
            "Bottle Golems",
        ],
        &["Insatiable Skittermaw", "Interceptor Mechan"],
        &["Mortus Strider", "Immortal Phoenix"],
        &["Bogwater Lumaret", "Kor Celebrant"],
        &["Odric's Outrider", "Excalbian Gamemaster"],
        &["Prying Blade", "Goldvein Pick"],
        &["Aerial Guide", "Pegasus Courser"],
        &["Fissure Wizard", "Viashino Racketeer"],
    ] {
        let [reference] = card(family[0]).triggers() else {
            panic!("expected a single printed trigger on {}", family[0])
        };
        for &name in &family[1..] {
            assert!(
                card(name).triggers().contains(reference),
                "{} and {name}",
                family[0]
            );
        }
    }
    for (a, b) in [
        ("Dalakos, Crafter of Wonders", "Renowned Weaponsmith"),
        ("Shadowspear", "The Fire Nation Drill"),
    ] {
        assert_eq!(
            card(a).try_activation(0).unwrap(),
            card(b).try_activation(0).unwrap(),
            "{a} and {b}"
        );
    }
}

#[test]
fn missing_intrinsic_mana_cannot_create_a_mana_ability() {
    let slot = activation_slots::INTRINSIC_FALLBACK;
    assert_eq!(Card::Shock.activation(slot).mana_production(), None);
    assert_eq!(Card::Shock.activation_cost_options(slot).next(), None);
    let green = Card::LlanowarElves.activation(slot);
    assert_eq!(
        green.mana_production(),
        Some(ManaProduction::Fixed([0, 0, 0, 0, 1, 0]))
    );
    // The legacy intrinsic slot and printed tap activations must agree,
    // including artifact creatures and artifact lands.
    for name in [
        "Druid of the Cowl",
        "Goobbue Gardener",
        "Woodland Mystic",
        "Elvish Mystic",
        "Fyndhorn Elves",
        "Copper Myr",
        "Golden Hind",
        "Leaf Gilder",
        "Orochi Sustainer",
        "Skyshroud Troopers",
        "Tree of Tales",
        "Wirewood Elf",
        "Tunnel Tipster",
    ] {
        assert_eq!(
            Card::from_name(name).unwrap().activation(0),
            green,
            "{name}"
        );
    }
}

#[test]
fn matching_modal_spells_share_their_labels_targets_and_effects() {
    for (a, b) in [
        ("Unbury", "Raise the Draugr"),
        ("Unbury", "Return from Extinction"),
        ("Azula Always Lies", "Subtle Strike"),
    ] {
        let card = Card::from_name(a).unwrap();
        assert!(matches!(card.effect(), Effect::Modal(_)));
        assert_eq!(
            card.effect(),
            Card::from_name(b).unwrap().effect(),
            "{a} and {b}"
        );
    }
}

#[test]
fn mixed_counter_payment_rejects_overdraw_atomically() {
    let initial = Counters::of(CounterKind::PlusOne, 2).with(CounterKind::Time, 1);
    let mut current = initial.clone();
    assert!(
        current
            .pay(&Counters::of(CounterKind::PlusOne, 1).with(CounterKind::Time, 2))
            .is_none()
    );
    assert_eq!(current, initial);
    assert!(
        current
            .pay(&Counters::of(CounterKind::PlusOne, 3))
            .is_none()
    );
    assert_eq!(current, initial);
    assert!(current.pay(&initial).is_some());
    assert!(current.is_empty());
}

#[test]
fn an_unrepresentable_fee_is_never_a_free_payment() {
    let max = ManaCost {
        colored: [u32::MAX; 6],
        generic: u32::MAX,
    };
    assert_eq!(Card::add_mana_cost(max, ManaCost::ZERO), Some(max));
    assert_eq!(
        Card::add_mana_cost(
            max,
            ManaCost {
                generic: 1,
                ..ManaCost::ZERO
            }
        ),
        None
    );
    assert_eq!(
        Card::add_mana_cost(
            max,
            ManaCost {
                colored: [0, 0, 0, 1, 0, 0],
                ..ManaCost::ZERO
            }
        ),
        None
    );
}

/// A deliberately inconsistent fixture changes life before asking for
/// evidence no spell supplied. Both action paths must undo the entire pass.
#[test]
fn failed_resolution_restores_the_game_and_both_views() {
    use crate::support::{act, cast, put, scenario};
    use rustmage::{
        Action, Error,
        Player::{P0, P1},
        Zone,
    };
    let _fixture = fixture_rules::activate(&[(
        Card::Shock,
        &CardRules {
            effect: Effect::Spell(
                TargetPlan::NONE,
                &[
                    const { Instruction::gain_life(3) },
                    Instruction::Mill(
                        PlayerSet::Controller,
                        MillAmount::Amount(AmountValue::LifeEventAmount),
                    ),
                ],
            ),
            ..CardRules::EMPTY
        },
    )]);
    let mut game = scenario(P0);
    let spell = put(&mut game, P0, "Shock", Zone::Hand);
    cast(&mut game, spell, None);
    let mut sibling = game.clone();
    assert!(sibling.state.stack.ptr_eq(&game.state.stack));
    act(&mut game, Action::Pass);
    assert!(sibling.state.stack.ptr_eq(&game.state.stack));
    let stacked = game.snapshot();
    let actor = game.actor().unwrap();
    let revision = game.revision();
    let menu = game.legal_actions();
    let index = menu
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let views = |game: &rustmage::Game| {
        [P0, P1].map(|p| serde_json::to_vec(&game.try_observe(p).unwrap()).unwrap())
    };
    let before = views(&game);
    for indexed in [false, true] {
        let result = if indexed {
            game.apply_index(actor, revision, index)
        } else {
            game.apply(actor, Action::Pass)
        };
        assert_eq!(result, Err(Error::InvalidState("saved life event")));
        assert_eq!(game.snapshot(), stacked);
        assert!(sibling.state.stack.ptr_eq(&game.state.stack));
        assert_eq!(game.revision(), revision);
        assert_eq!(game.legal_actions(), menu);
        assert_eq!(views(&game), before);
    }
    game.apply(actor, Action::Concede).unwrap();
    assert!(game.outcome().is_some());
    sibling.state.stack.clear();
    assert!(sibling.state.stack.is_empty());
    sibling.restore(&stacked).unwrap();
    assert_eq!(sibling.snapshot(), stacked);
}

#[test]
fn invalid_catalogue_ids_are_rejected_before_reading_characteristics() {
    use rustmage::{Config, DeckRules, Error, Game, OutsideGameConfig, OutsideGameMode, Player};
    let missing = Card::test_index(u16::MAX);
    let valid = Config {
        decks: [vec![Card::Forest; 7], vec![Card::Island; 7]],
        seed: 1,
        starting_player: Player::P0,
        deck_rules: DeckRules::Freeform,
    };
    let mut main = valid.clone();
    main.decks[0][0] = missing;
    assert!(matches!(Game::new(main), Err(Error::InvalidDeck(_))));
    assert!(matches!(
        Game::new_with_commanders(valid.clone(), [Some(missing), None]),
        Err(Error::InvalidDeck(_))
    ));
    // Constructed setup also counts copies across main deck and sideboard.
    // Neither constructor may read a card's deck limit before checking its ID.
    let mut constructed = Config {
        decks: [vec![Card::Forest; 60], vec![Card::Island; 60]],
        deck_rules: DeckRules::Constructed,
        ..valid.clone()
    };
    constructed.decks[0][0] = missing;
    let sideboard = OutsideGameConfig {
        mode: OutsideGameMode::ConstructedSideboard,
        pools: [vec![], vec![]],
    };
    assert!(matches!(
        Game::new_with_outside(constructed.clone(), sideboard.clone()),
        Err(Error::InvalidDeck(_))
    ));
    assert!(matches!(
        rustmage::SearchGame::new_with_outside(constructed, sideboard),
        Err(Error::InvalidDeck(_))
    ));
    let outside = OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [vec![missing], vec![]],
    };
    assert!(matches!(
        Game::new_with_outside(valid, outside),
        Err(Error::InvalidDeck(_))
    ));
}

#[test]
fn missing_pending_data_never_becomes_valid_evidence() {
    use crate::support::scenario;
    use rustmage_core::engine::{Action, Error, Pending, Player};
    let player = Player::P0;
    for (pending, reason) in [
        (Pending::Damage, "damage choice"),
        (Pending::Legend { player }, "sba batch"),
        (Pending::HandLibrarySearch { player }, "hand library search"),
        (Pending::LibraryGraveyardSearch { player }, "zone search"),
        (Pending::PayCosts { player }, "active announcement"),
        (Pending::ResolutionMana { player }, "active resolution"),
        (Pending::Enlist { player }, "attack enlist"),
        (Pending::AttackExert { player }, "attack exert"),
        (Pending::AttackPayment { player }, "combat payment"),
        (Pending::BlockPayment { player }, "combat payment"),
    ] {
        let mut game = scenario(player);
        game.state.pending = pending;
        let revision = game.revision();
        let error = Error::InvalidState(reason);
        assert_eq!(game.try_legal_actions(), Err(error.clone()));
        assert_eq!(game.try_legal_action_space().unwrap_err(), error);
        assert_eq!(game.try_observe(Player::P0).unwrap_err(), error);
        let mut stale = vec![Action::Pass];
        game.legal_actions_into(&mut stale);
        assert!(stale.is_empty());
        assert_eq!(game.apply_index(Player::P0, revision, 1), Err(error));
        assert_eq!(game.revision(), revision);
        game.apply(Player::P0, Action::Concede).unwrap();
    }
}
