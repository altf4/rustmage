use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const VOLO: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CreatureTypeUnsharedWithBattlefieldAndGraveyard,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CopyCapturedSpell {
            count: SpellCopyCount::One,
            retarget: false,
        }],
    }],
    ..CardRules::EMPTY
};

const TARRASQUE: CardRules = CardRules {
    effect: Effect::Creature(10, 10),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: StatValue::SourceWasCast,
                keywords: Keywords::HASTE,
            },
            StaticAbilityFragment::SourceConditionalWard {
                condition: StatValue::SourceWasCast,
                ability: 0,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::Ward),
        targets: TargetPlan::NONE,
        program: &[Instruction::CounterUnlessPay {
            cost: ManaCost {
                colored: [0; 6],
                generic: 10,
            },
            subject: CounterSubject::Related,
            exile: false,
            unpaid_skip: 0,
        }],
    }],
    ..CardRules::EMPTY
};

const DRIZZT: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureDiesWithPowerGreaterThanSource,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCountersScaled {
            subject: Subject::Source,
            kind: CounterKind::PlusOne,
            amount: AmountValue::DeathPowerAboveSource,
        }],
    }],
    ..CardRules::EMPTY
};

const LAND_ANIMATION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 2,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        &[Instruction::AnimateTargetsWithAbility {
            spec: AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::HASTE,
                duration: AnimationDuration::Permanent,
            },
            kind: SelfGrantedAbilityKind::ControllerLandStats,
        }],
    ),
    ..CardRules::EMPTY
};

const BEAR_BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(2),
    own_turn: true,
    condition: None,
};
const BEAR_FORM: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::SourceControllerTurnCreatureTypes(&["Bear"]),
            StaticAbilityFragment::BaseStatSetter(0, BEAR_BASE),
        ],
    }],
    extras: &CardExtras {
        base_stat_setter: Some(BEAR_BASE),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn count_battlefield(game: &Game, name: &str, player: Player) -> usize {
    let card = Card::from_name(name).unwrap();
    game.state
        .objects
        .iter()
        .filter(|object| {
            object.card == card && object.zone == Zone::Battlefield && object.controller == player
        })
        .count()
}

#[test]
fn creature_cast_compares_both_zones_at_cast_and_copies_even_if_original_is_countered() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &VOLO)]);
    for player in [Player::P0, Player::P1] {
        for (owner, zone, name, qualifies) in [
            (player, Zone::Battlefield, "Grizzly Bears", false),
            (player, Zone::Graveyard, "Grizzly Bears", false),
            (player, Zone::Graveyard, "Three Tree Mascot", false),
            (player.other(), Zone::Battlefield, "Grizzly Bears", true),
            (player.other(), Zone::Graveyard, "Three Tree Mascot", true),
            (player, Zone::Graveyard, "Forest", true),
        ] {
            let mut game = scenario(player);
            put(&mut game, player, "Hill Giant", Zone::Battlefield);
            let existing = put(&mut game, owner, name, zone);
            let original = put(&mut game, player, "Grizzly Bears", Zone::Hand);
            cast(&mut game, original, None);
            assert_eq!(
                game.state.stack.len(),
                1 + usize::from(qualifies),
                "{name} {zone:?} {owner:?}"
            );
            // A changed type pool cannot turn on a missed trigger or turn off a captured one.
            game.move_object(existing, Zone::Exile);
            if qualifies {
                put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
                act(&mut game, Action::Pass);
                let counter = put(&mut game, player.other(), "Cancel", Zone::Hand);
                cast(&mut game, counter, Some(Target::Spell(original)));
            }
            settle(&mut game);
            assert_eq!(
                game.object_view(original).zone,
                if qualifies {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(count_battlefield(&game, "Grizzly Bears", player), 1);
            assert_eq!(game.state.players[player.index()].spells_cast_this_turn, 1);
        }
    }
}

#[test]
fn cast_entry_receipt_follows_control_and_is_absent_from_the_permanent_spell_copy_or_blink() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &VOLO), (Card::GrizzlyBears, &TARRASQUE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let original = put(&mut game, player, "Grizzly Bears", Zone::Exile);
    game.grant_exile_free_permission_until_end(player, game.object_ref(original));
    act(
        &mut game,
        Action::AnnounceExileFree {
            card: original,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    let copy = game
        .state
        .objects
        .iter()
        .enumerate()
        .find(|(id, object)| {
            *id as CardId != original
                && object.zone == Zone::Battlefield
                && object.card == Card::GrizzlyBears
        })
        .unwrap()
        .0 as CardId;
    assert!(game.object_view(original).entered_from_cast_spell);
    assert!(
        game.object_view(original)
            .keywords
            .contains(Keywords::HASTE)
    );
    assert!(!game.object_view(copy).entered_from_cast_spell);
    assert!(!game.object_view(copy).keywords.contains(Keywords::HASTE));
    game.change_controller(game.object_ref(original), player.other());
    assert!(
        game.object_view(original)
            .keywords
            .contains(Keywords::HASTE)
    );
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(original)));
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    let checkpoint = game.snapshot();
    reject(&mut game, Action::PayResolutionMana { payment: [1; 6] });
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.object_view(original).damage, 0);
    game.restore(&checkpoint).unwrap();
    let pay_ten = game.legal_actions().into_iter().find(|action|
        matches!(action, Action::PayResolutionMana { payment } if payment.iter().sum::<u32>() == 10)
    ).unwrap();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|action| *action == pay_ten)
        .unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, pay_ten);
    assert_eq!(game.snapshot(), indexed.snapshot());
    settle(&mut game);
    assert_eq!(game.object_view(original).damage, 2);
    game.move_object(original, Zone::Exile);
    game.move_object(original, Zone::Battlefield);
    assert!(!game.object_view(original).entered_from_cast_spell);
    assert!(
        !game
            .object_view(original)
            .keywords
            .contains(Keywords::HASTE)
    );
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    game.change_controller(game.object_ref(original), player.other());
    cast(&mut game, shock, Some(Target::Card(original)));
    assert_eq!(game.state.stack.len(), 1);
}

#[test]
fn granted_land_size_counts_its_current_controllers_lands_and_depends_on_retaining_the_ability() {
    let marker = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(marker, &LAND_ANIMATION)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let land = put(&mut game, player, "Evolving Wilds", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
        put(&mut game, player, "Forest", Zone::Battlefield);
        let foreign = put(&mut game, player.other(), "Plains", Zone::Battlefield);
        let spell = put(&mut game, player, "Opt", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(foreign),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(land).kinds & 3, 3);
        assert!(game.object_view(land).tapped);
        assert!(game.object_view(land).keywords.contains(Keywords::HASTE));
        assert_eq!(game.stats(land), Stats::from(2));
        put(&mut game, player, "Mountain", Zone::Battlefield);
        assert_eq!(game.stats(land), Stats::from(3));
        game.change_controller(game.object_ref(land), player.other());
        assert_eq!(game.stats(land), Stats::from(2));
        // A newer static blank and 1/1 setter removes the grant. Removing it restores the land's own setter.
        let aura = put(&mut game, player, "Witness Protection", Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(land)));
        settle(&mut game);
        assert_eq!(game.stats(land), Stats::from(1));
        assert!(!game.object_view(land).keywords.contains(Keywords::HASTE));
        game.move_object(aura, Zone::Graveyard);
        assert_eq!(game.stats(land), Stats::from(2));
        assert!(game.object_view(land).keywords.contains(Keywords::HASTE));
        game.move_object(land, Zone::Exile);
        game.move_object(land, Zone::Battlefield);
        assert!(!game.is_creature(land));
    }
}

#[test]
fn controller_turn_form_replaces_creature_types_and_preserves_counters_and_card_types() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &BEAR_FORM)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    game.set_counters(source, Counters::of(CounterKind::PlusOne, 1));
    assert!(game.has_subtype(source, "Bear"));
    assert!(!game.has_subtype(source, "Giant"));
    assert_eq!(
        game.stats(source),
        Stats {
            power: 5,
            toughness: 3
        }
    );
    game.change_controller(game.object_ref(source), player.other());
    assert!(!game.has_subtype(source, "Bear"));
    assert!(game.has_subtype(source, "Giant"));
    assert_eq!(
        game.stats(source),
        Stats {
            power: 3,
            toughness: 5
        }
    );
}

#[test]
fn dying_power_is_signed_and_frozen_but_the_source_power_is_rechecked_at_resolution() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRIZZT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let dead = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.objects[source as usize].growth.power = -6;
    game.state.objects[dead as usize].growth.power = -3;
    assert_eq!((game.stats(source).power, game.stats(dead).power), (-3, -1));
    let removal = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(dead)));
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    let checkpoint = game.snapshot();
    game.move_object(dead, Zone::Battlefield);
    game.state.objects[dead as usize].growth.power = 20;
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
    game.restore(&checkpoint).unwrap();
    game.set_counters(source, Counters::of(CounterKind::PlusOne, 3));
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
    game.restore(&checkpoint).unwrap();
    game.move_object(source, Zone::Exile);
    game.move_object(source, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 0);
}

#[test]
fn a_second_death_trigger_can_grow_the_source_out_of_range_of_the_first() {
    let player = Player::P0;
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DRIZZT)]);
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    for (controller, bonus) in [(player, 3), (player.other(), 4)] {
        let bear = put(&mut game, controller, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[bear as usize].growth.power = bonus;
        let removal = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(bear)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    }
    assert_eq!(game.state.stack.len(), 2);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
}

#[test]
fn actual_graveyard_exiles_are_counted_separately_for_counters_and_life() {
    const RULES: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::DamagedPlayerObject {
                    zone: TargetZone::Graveyard,
                    kinds: 0,
                },
                min: 0,
                max: usize::MAX,
            }),
            program: &[
                Instruction::UpToTargets(AmountValue::DamageEventAmount),
                Instruction::ExileTargetsRemember,
                Instruction::PutCountersScaled {
                    subject: Subject::Source,
                    kind: CounterKind::PlusOne,
                    amount: AmountValue::MilledCardKinds {
                        any: 1,
                        excluded: 0,
                    },
                },
                Instruction::GainLifeScaled(
                    PlayerSet::Controller,
                    AmountValue::MilledCardKinds {
                        any: 0,
                        excluded: 1,
                    },
                ),
            ],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RULES)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let frog = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let dead = put(&mut game, p.other(), "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, p.other(), "Mountain", Zone::Graveyard);
    let spell = put(&mut game, p.other(), "Shock", Zone::Graveyard);
    let own = put(&mut game, p, "Forest", Zone::Graveyard);
    game.state.pending = Pending::Attackers;
    game.state.step = Step::Attackers;
    act(&mut game, Action::Attack { card: frog });
    act(&mut game, Action::FinishAttackers);
    for _ in 0..48 {
        if matches!(game.state.pending, Pending::Targets { .. }) {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::FinishBlockers | Action::Pass | Action::AssignDamage { .. }
            )
        });
    }
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    let no_targets = game.snapshot();
    for id in [dead, land, spell] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let chosen = game.snapshot();
    game.move_object(spell, Zone::Hand);
    game.move_object(spell, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(dead).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Exile);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(frog, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[p.index()].life, 21);
    game.restore(&chosen).unwrap();
    game.move_object(frog, Zone::Exile);
    game.move_object(frog, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.counter_count(frog, CounterKind::PlusOne), 0);
    assert_eq!(game.state.players[p.index()].life, 22);
    game.restore(&no_targets).unwrap();
    act(&mut game, Action::FinishTargets);
    settle(&mut game);
    assert_eq!(game.object_view(dead).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].life, 20);
}

#[test]
fn damage_callback_uses_each_actual_opposing_recipient_and_survives_its_source() {
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfEnters,
                targets: TargetPlan::NONE,
                program: &[Instruction::ScheduleTurnTrigger {
                    event: TurnCallbackEvent::OpponentCreatureDealtDamage,
                    ability: 1,
                    once: false,
                }],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::NONE,
                program: &[Instruction::DestroyEventPermanent],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Hill Giant", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    game.move_object(source, Zone::Exile);
    for (controller, blink, should_die) in [
        (p.other(), false, true),
        (p.other(), true, false),
        (p, false, false),
    ] {
        let target = put(&mut game, controller, "Serra Angel", Zone::Battlefield);
        let damage = put(&mut game, p, "Shock", Zone::Hand);
        cast(&mut game, damage, Some(Target::Card(target)));
        pass_pair(&mut game);
        assert_eq!(game.state.stack.len(), usize::from(controller != p));
        if blink {
            game.move_object(target, Zone::Exile);
            game.move_object(target, Zone::Battlefield);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(target).zone,
            if should_die {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
    game.finish_cleanup();
    game.state.active = p;
    game.state.priority = p;
    game.state.step = Step::Main1;
    game.state.players[p.index()].mana = [8; 6];
    let protected = put(&mut game, p.other(), "Serra Angel", Zone::Battlefield);
    let damage = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, damage, Some(Target::Card(protected)));
    settle(&mut game);
    assert_eq!(game.object_view(protected).zone, Zone::Battlefield);
}

const EXACT_SEARCH: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 1, 0],
            tap: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureSearchResult,
            Instruction::SearchCreatureExactManaValueWithoutShuffle(
                AmountValue::SourceCounterQuantity(CounterKind::Harmony),
            ),
            Instruction::IfSearchedCardLegendary { skip: 1 },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 1,
                tapped: false,
            },
            Instruction::ShuffleAfterSearches,
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn private_exact_search_keeps_the_departed_sources_counters_and_checks_the_card_actually_found() {
    let marker = Card::from_name("Buried Treasure").unwrap();
    let _rules = fixture_rules::activate(&[(marker, &EXACT_SEARCH)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Buried Treasure", Zone::Battlefield);
    game.set_counters(source, Counters::of(CounterKind::Harmony, 2));
    let ordinary = put(&mut game, p, "Bear Cub", Zone::Library);
    let legendary = put(&mut game, p, "Giada, Font of Hope", Zone::Library);
    let below = put(&mut game, p, "Llanowar Elves", Zone::Library);
    let above = put(&mut game, p, "Hill Giant", Zone::Library);
    act(
        &mut game,
        Action::Activate {
            card: source,
            ability: 0,
            target: None,
            counter_payment: Counters::default(),
            payment: [0, 0, 0, 0, 4, 0],
        },
    );
    game.move_object(source, Zone::Graveyard);
    game.move_object(source, Zone::Battlefield);
    pass_pair(&mut game);
    assert!(matches!(game.state.pending,Pending::EffectSearch {player} if player==p));
    assert!(game.observe(p.other()).actions.is_empty());
    reject(&mut game, Action::ChooseSearch { card: below });
    reject(&mut game, Action::ChooseSearch { card: above });
    let checkpoint = game.snapshot();
    for (choice, reward) in [
        (None, false),
        (Some(ordinary), false),
        (Some(legendary), true),
    ] {
        game.restore(&checkpoint).unwrap();
        if let Some(card) = choice {
            act(&mut game, Action::ChooseSearch { card });
        }
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        if let Some(card) = choice {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
            assert!(
                game.observe(p.other())
                    .objects
                    .iter()
                    .any(|row| row.reference == game.object_ref(card))
            );
        }
        let treasures = game
            .state
            .objects
            .iter()
            .filter(|o| {
                o.zone == Zone::Battlefield && o.is_token() && o.card.has_subtype("Treasure")
            })
            .count();
        assert_eq!(treasures, usize::from(reward));
    }
}

#[test]
fn legendary_top_selection_reveals_only_selected_cards_and_gains_life_only_for_the_legendary_pick()
{
    const LOOK: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::SelectLibraryToHandGainLifeIfLegendary {
                effect: LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 6,
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(1),
                        optional: true,
                        reveal: true,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::Fixed(6),
                    destination: LibraryPickDestination::Hand,
                    public: false,
                    maximum_mana_value: None,
                },
                life: 3,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &LOOK)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let legend = put(&mut game, p, "Giada, Font of Hope", Zone::Library);
    let ordinary = put(&mut game, p, "Bear Cub", Zone::Library);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert!(game.observe(p.other()).library_selection.is_none());
    let checkpoint = game.snapshot();
    for chosen in [None, Some(ordinary), Some(legend)] {
        game.restore(&checkpoint).unwrap();
        if let Some(card) = chosen {
            act(&mut game, Action::SelectLibrary { card });
        }
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[p.index()].life,
            if chosen == Some(legend) { 23 } else { 20 }
        );
        for id in [ordinary, legend] {
            assert_eq!(
                game.object_view(id).zone,
                if chosen == Some(id) {
                    Zone::Hand
                } else {
                    Zone::Library
                }
            );
            assert_eq!(
                game.observe(p.other())
                    .objects
                    .iter()
                    .any(|row| row.reference == game.object_ref(id)),
                chosen == Some(id)
            );
        }
    }
}

#[test]
fn private_search_excludes_the_printed_name_and_each_name_already_selected() {
    const SEARCH: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::SearchDifferentNames(SearchSpec {
                filter: SearchFilter::AllOf(&[
                    SearchFilter::Subtype("Dragon"),
                    SearchFilter::NotNamed("Shivan Dragon"),
                ]),
                maximum: 5,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: true,
            })],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let banned = put(&mut game, p, "Shivan Dragon", Zone::Library);
    let first = put(&mut game, p, "Dragon Whelp", Zone::Library);
    let second = put(&mut game, p, "Dragon Whelp", Zone::Library);
    let changer = put(&mut game, p, "Three Tree Mascot", Zone::Library);
    let wrong_type = put(&mut game, p, "Bear Cub", Zone::Library);
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    for card in [banned, wrong_type] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: first });
    reject(&mut game, Action::ChooseSearch { card: second });
    act(&mut game, Action::ChooseSearch { card: changer });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    for card in [first, changer] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    for card in [banned, second, wrong_type] {
        assert_eq!(game.object_view(card).zone, Zone::Library);
    }
}

#[test]
fn delayed_death_copy_keeps_the_original_recipe_and_rounded_down_entry_count() {
    const JELLY: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfDiesWithCounterAtLeast {
                    kind: CounterKind::PlusOne,
                    minimum: 2,
                },
                targets: TargetPlan::NONE,
                program: &[Instruction::ScheduleDeathCopyWithCountersAtNextEnd {
                    ability: 1,
                    kind: CounterKind::PlusOne,
                    divisor: std::num::NonZeroU16::new(2).unwrap(),
                }],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::NONE,
                program: &[Instruction::CopyCreatureFromDeathEvent(
                    &CopyExceptions::NONE,
                )],
            },
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &JELLY)]);
    let p = Player::P0;
    for counters in [1u64, 2, 5] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        game.set_counters(source, Counters::of(CounterKind::PlusOne, counters));
        let kill = put(&mut game, p, "Murder", Zone::Hand);
        cast(&mut game, kill, Some(Target::Card(source)));
        pass_pair(&mut game);
        assert_eq!(game.state.stack.len(), usize::from(counters >= 2));
        settle(&mut game);
        game.move_object(source, Zone::Exile);
        game.move_object(source, Zone::Battlefield);
        game.set_counters(source, Counters::of(CounterKind::PlusOne, 10));
        game.begin_step(Step::End);
        game.give_priority();
        game.prepare_triggers();
        assert_eq!(game.state.stack.len(), usize::from(counters >= 2));
        let checkpoint = game.snapshot();
        settle(&mut game);
        let copied = game
            .state
            .objects
            .iter()
            .enumerate()
            .find(|(_, o)| {
                o.zone == Zone::Battlefield && o.card == Card::GrizzlyBears && o.is_token()
            })
            .map(|(id, _)| id as CardId);
        assert_eq!(
            copied.map(|id| game.counter_count(id, CounterKind::PlusOne)),
            (counters >= 2).then_some(counters / 2)
        );
        game.restore(&checkpoint).unwrap();
        settle(&mut game);
        assert_eq!(
            count_battlefield(&game, "Grizzly Bears", p),
            1 + usize::from(counters >= 2)
        );
    }
}
