//! Generic boundaries exposed by the full ECL candidate scenarios.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

macro_rules! form_aura {
    ($form:expr) => {
        CardRules {
            effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE))),
            aura: Some(AuraSpec::CREATURE),
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Type,
                fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                    &AttachedCharacteristics {
                        name: None,
                        form: $form,
                        creature_types: &["Noggle"],
                        colors: &[],
                        base: Some((1, 1)),
                    },
                )],
            }],
            ..CardRules::EMPTY
        }
    };
}
const PRESERVE: CardRules = form_aura!(PermanentForm::Preserve);
const COLORLESS: CardRules = form_aura!(PermanentForm::PreserveWithColors);
const LIBRARY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Union(&[
            TargetRule::SPELL,
            TargetRule::CREATURE,
        ]))),
        &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
    ),
    ..CardRules::EMPTY
};
const LINKED: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfLeaves,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnLinkedExileToHand],
    }],
    ..CardRules::EMPTY
};
const BARRIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};
macro_rules! counter_replacement {
    ($factor:expr, $add:expr) => {
        CardRules {
            effect: Effect::Permanent,
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::Replacement(
                    0,
                    ReplacementSpec::Counters {
                        filter: ReplacementFilter::Permanent,
                        kind: None,
                        factor: $factor,
                        add: $add,
                        effects_only: false,
                    },
                )],
            }],
            ..CardRules::EMPTY
        }
    };
}
const DOUBLE: CardRules = counter_replacement!(2, 0);
const ADD: CardRules = counter_replacement!(1, 1);
fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn owned(g: &mut Game, action: Action) {
    let actor = g.actor().unwrap();
    let before = g.snapshot();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut child = g.clone();
    child.apply_index(actor, child.revision(), index).unwrap();
    g.apply(actor, action.clone()).unwrap();
    assert_eq!(g.snapshot(), child.snapshot());
    for viewer in [Player::P0, Player::P1] {
        assert_eq!(
            serde_json::to_value(g.observe(viewer)).unwrap(),
            serde_json::to_value(child.observe(viewer)).unwrap()
        );
    }
    let after = g.snapshot();
    g.restore(&before).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), after);
}

#[test]
fn colorless_and_unchanged_colors_remain_distinct_while_preserving_card_types() {
    let _scope = fixture_rules::activate(&[
        (card("Pacifism"), &PRESERVE),
        (card("Witness Protection"), &COLORLESS),
    ]);
    for p in [Player::P0, Player::P1] {
        for (name, colorless) in [("Pacifism", false), ("Witness Protection", true)] {
            let mut g = scenario(p);
            let creature = put(&mut g, p.other(), "Juggernaut", Zone::Battlefield);
            g.set_color_effects(&[creature], 1, AnimationDuration::Permanent);
            let aura = put(&mut g, p, name, Zone::Hand);
            cast(&mut g, aura, Some(Target::Card(creature)));
            settle(&mut g);
            assert_eq!(g.current_kinds(creature) & (1 | 16), 1 | 16);
            assert!(g.has_subtype(creature, "Noggle"));
            assert_eq!(stats(&g, creature), (1, 1));
            assert_eq!(
                g.object_view(creature).colors,
                if colorless { 0 } else { 1 }
            );
            g.set_color_effects(&[creature], 2, AnimationDuration::Permanent);
            assert_eq!(g.object_view(creature).colors, 2, "later color change wins");
            g.move_object(aura, Zone::Graveyard);
            assert_eq!(g.object_view(creature).colors, 2);
            assert_eq!(g.current_kinds(creature) & (1 | 16), 1 | 16);
        }
    }
}

#[test]
fn copy_exception_changeling_needs_a_creature_or_kindred_card_type() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let land = put(&mut g, p, "Forest", Zone::Battlefield);
        let object = g.object_ref(land);
        let mut recipe = CopyRecipe::new(Card::Forest);
        recipe.overrides = Some(CopyOverrides {
            keywords: Keywords::CHANGELING,
            ..CopyOverrides::NONE
        });
        g.apply_temporary_copy(object, recipe, CopyDeadline::WhileSource { source: object });
        assert!(g.keywords(land).contains(Keywords::CHANGELING));
        assert!(g.has_subtype(land, "Forest"));
        assert!(!g.has_subtype(land, "Elf"));
        g.change_object_form(
            object,
            AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: Some((2, 2)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            characteristic_layers::AnimationTypeMode::AddCreature,
        );
        assert!(g.has_subtype(land, "Elf"));
        g.expire_animations();
        assert!(!g.has_subtype(land, "Elf"));
        assert!(g.has_subtype(land, "Forest"));

        let kindred_land = put(&mut g, p, "Forest", Zone::Battlefield);
        let kindred_object = g.object_ref(kindred_land);
        let mut kindred_recipe = CopyRecipe::new(Card::Forest);
        kindred_recipe.overrides = Some(CopyOverrides {
            kinds: Some(2 | 128),
            keywords: Keywords::CHANGELING,
            ..CopyOverrides::NONE
        });
        g.apply_temporary_copy(
            kindred_object,
            kindred_recipe,
            CopyDeadline::WhileSource {
                source: kindred_object,
            },
        );
        assert_eq!(g.current_kinds(kindred_land), 2 | 128);
        assert!(g.has_subtype(kindred_land, "Forest"));
        assert!(g.has_subtype(kindred_land, "Elf"));
    }
}

#[test]
fn controller_chooses_the_exact_graveyard_card_position_in_its_owners_library() {
    const PLACE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
                0,
                TargetRelation::Any,
            ))),
            &[
                Instruction::OwnerLibrary(OwnerLibraryChoice::ControllerChoosesTopOrBottom),
                Instruction::gain_life(1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::Shock, &PLACE)]);
    for caster in [Player::P0, Player::P1] {
        let owner = caster.other();
        let mut game = scenario(caster);
        let target = put(&mut game, owner, "Hill Giant", Zone::Graveyard);
        let old = game.object_ref(target);
        game.move_object(target, Zone::Exile);
        game.move_object(target, Zone::Graveyard);
        let object = game.object_ref(target);
        let spell = put(&mut game, caster, "Shock", Zone::Hand);
        cast(&mut game, spell, Some(Target::Card(target)));
        let source = game.object_ref(spell);

        let mut stale = game.clone();
        stale.move_object(target, Zone::Exile);
        stale.move_object(target, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(target).zone, Zone::Graveyard);
        assert!(stale.observe(caster).last_target_library_move.is_none());
        assert_eq!(stale.state.players[caster.index()].life, 20);

        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.actor(), Some(caster));
        let view = game.observe(caster).target_library.unwrap();
        assert_eq!(
            (view.player, view.source, view.target),
            (caster, source, object)
        );
        assert!(game.observe(owner).target_library.is_none());
        let choose = |object, destination| Action::ChooseLibraryDestination {
            object,
            destination,
        };
        reject(&mut game, choose(old, LibraryDestination::Top));
        reject(&mut game, choose(object, LibraryDestination::SecondFromTop));
        let saved = game.snapshot();
        assert_eq!(
            game.apply(owner, choose(object, LibraryDestination::Bottom)),
            Err(Error::WrongActor)
        );
        assert_eq!(game.snapshot(), saved);
        for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
            game.restore(&saved).unwrap();
            owned(&mut game, choose(object, destination));
            settle(&mut game);
            assert_eq!(game.state.players[caster.index()].life, 21);
            let library = &game.state.players[owner.index()].library;
            let top = destination == LibraryDestination::Top;
            assert_eq!(
                if top { library.last() } else { library.first() },
                Some(&target)
            );
            let after = game.object_ref(target);
            for viewer in [owner, caster] {
                let observation = game.observe(viewer);
                assert!(observation.target_library.is_none());
                let placed = observation.last_target_library_move.unwrap();
                assert_eq!(
                    (placed.source, placed.target_before, placed.target_after),
                    (source, object, after)
                );
                assert_eq!((placed.owner, placed.destination), (owner, destination));
                let known = observation.known_library_top[owner.index()];
                assert_eq!(known.is_some(), top);
                if let Some(known) = known {
                    assert_eq!(known.card, Card::HillGiant);
                    assert_eq!(
                        known.object,
                        if viewer == owner {
                            after
                        } else {
                            RevealedLibraryCard::FACE_ONLY
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn owner_library_moves_uncounterable_spells_and_copies_with_exact_owned_choices() {
    let _scope = fixture_rules::activate(&[(Card::Shock, &LIBRARY)]);
    for p in [Player::P0, Player::P1] {
        for (copy, empty_library) in [(false, false), (false, true), (true, false)] {
            for destination in [LibraryDestination::Top, LibraryDestination::Bottom] {
                let mut g = scenario(p);
                if empty_library {
                    while let Some(card) = g.top_library_card(p) {
                        g.move_object(card, Zone::Graveyard);
                    }
                }
                let original = put(&mut g, p, "Sphinx of the Final Word", Zone::Hand);
                cast(&mut g, original, None);
                assert!(!g.counter_stack_item(g.state.stack.last().unwrap().id, false));
                let (target, bound) = if copy {
                    let template = g.state.stack.last().unwrap().clone();
                    let packet = g.allocate_spell_copy(&template, p);
                    let id = packet.source.unwrap().id;
                    let bound = Target::Stack(packet.id);
                    g.state.stack.push(packet);
                    (id, bound)
                } else {
                    (original, Target::Spell(original))
                };
                let library = g.state.players[p.index()].library.clone();
                let prior_top = g.top_library_card(p).map(|id| g.object_ref(id));
                if let Some(prior) = prior_top {
                    g.remember_private_library_top(p, p, prior);
                }
                act(&mut g, Action::Pass);
                let bounce = put(&mut g, p.other(), "Shock", Zone::Hand);
                cast(&mut g, bounce, Some(bound));
                act(&mut g, Action::Pass);
                act(&mut g, Action::Pass);
                assert!(matches!(g.state.pending, Pending::TargetLibrary { .. }));
                assert_eq!(g.actor(), Some(p));
                assert!(g.observe(p.other()).target_library.is_none());
                let object = g.object_ref(target);
                reject(
                    &mut g,
                    Action::ChooseLibraryDestination {
                        object,
                        destination: LibraryDestination::SecondFromTop,
                    },
                );
                owned(
                    &mut g,
                    Action::ChooseLibraryDestination {
                        object,
                        destination,
                    },
                );
                settle(&mut g);
                if copy || destination == LibraryDestination::Bottom && !empty_library {
                    assert_eq!(
                        g.observe(p).known_library_top[p.index()]
                            .as_ref()
                            .map(|top| top.object),
                        prior_top
                    );
                    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
                } else {
                    assert_eq!(
                        g.observe(p).known_library_top[p.index()].unwrap().object,
                        g.object_ref(target)
                    );
                    let seen = g.observe(p.other()).known_library_top[p.index()].unwrap();
                    assert_eq!(
                        (seen.object, seen.card),
                        (RevealedLibraryCard::FACE_ONLY, g.object_view(target).card)
                    );
                }
                if copy {
                    assert_eq!(g.object_view(target).zone, Zone::Outside);
                    assert_eq!(g.state.players[p.index()].library, library);
                    assert_eq!(g.object_view(original).zone, Zone::Battlefield);
                } else {
                    assert_eq!(g.object_view(original).zone, Zone::Library);
                    let cards = &g.state.players[p.index()].library;
                    assert_eq!(
                        if destination == LibraryDestination::Top {
                            cards.last()
                        } else {
                            cards.first()
                        },
                        Some(&original)
                    );
                }
            }
        }
    }
}

#[test]
fn explore_reveals_and_moves_the_card_even_when_placement_is_prohibited() {
    const EXPLORE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::Explore(Subject::Targets)],
        ),
        ..CardRules::EMPTY
    };
    let _scope =
        fixture_rules::activate(&[(Card::Shock, &EXPLORE), (card("Ghost Vacuum"), &BARRIER)]);
    for p in [Player::P0, Player::P1] {
        for prohibited in [false, true] {
            let mut g = scenario(p);
            let creature = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            if prohibited {
                put(&mut g, p, "Ghost Vacuum", Zone::Battlefield);
            }
            let nonland = put(&mut g, p, "Opt", Zone::Library);
            let spell = put(&mut g, p, "Shock", Zone::Hand);
            cast(&mut g, spell, Some(Target::Card(creature)));
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            let choice = g.observe(p).explore_choice.unwrap();
            assert_eq!(choice.revealed.object, g.object_ref(nonland));
            assert_eq!(choice.counter_added, !prohibited);
            owned(
                &mut g,
                Action::ChooseExplore {
                    object: choice.revealed.object,
                    graveyard: true,
                },
            );
            assert_eq!(g.object_view(nonland).zone, Zone::Graveyard);
            assert_eq!(
                g.counter_count(creature, CounterKind::PlusOne),
                u64::from(!prohibited)
            );
            assert_eq!(
                g.observe(p).last_explore.unwrap().counter_added,
                !prohibited
            );
        }
    }
}

#[test]
fn an_impossible_optional_counter_takes_the_otherwise_cast_route() {
    let _scope = fixture_rules::activate(&[(card("Ghost Vacuum"), &BARRIER)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let widow = put(&mut g, p, "Black Widow, Super Spy", Zone::Battlefield);
        put(&mut g, p, "Ghost Vacuum", Zone::Battlefield);
        let nonland = put(&mut g, p.other(), "Opt", Zone::Library);
        g.apply_damage_batch(&[DamageEvent {
            source: g.damage_source(widow),
            target: Target::Player(p.other()),
            amount: 2,
            combat: true,
            preventable: true,
        }]);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.counter_count(widow, CounterKind::PlusOne), 0);
        assert_eq!(g.object_view(nonland).zone, Zone::Exile);
        assert!(g.can_cast_exiled_card(p, nonland));
        assert!(!g.can_cast_exiled_card(p.other(), nonland));
    }
}

#[test]
fn linked_return_uses_the_departed_ability_acquisition_and_original_owner() {
    let _scope = fixture_rules::activate(&[(card("Swiftfoot Boots"), &LINKED)]);
    for p in [Player::P0, Player::P1] {
        for copied in [false, true] {
            let mut g = scenario(p);
            let source = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
            let old = put(&mut g, p.other(), "Grizzly Bears", Zone::Exile);
            let object = g.object_ref(source);
            let link = LinkedExileView {
                source: object,
                exiled: g.object_ref(old),
                ability_origin: None,
                acquired_link_cohort: None,
                exiled_turn: g.state.turn,
            };
            g.state
                .linked_choices
                .get_or_insert_default()
                .links
                .push(link);
            let fresh = if copied {
                g.apply_temporary_copy(
                    object,
                    CopyRecipe::new(card("Swiftfoot Boots")),
                    CopyDeadline::WhileSource { source: object },
                );
                let origin = g.copy_ability_origin(object);
                assert!(origin.is_some());
                let fresh = put(&mut g, p.other(), "Hill Giant", Zone::Exile);
                let link = LinkedExileView {
                    source: object,
                    exiled: g.object_ref(fresh),
                    ability_origin: origin,
                    acquired_link_cohort: None,
                    exiled_turn: g.state.turn,
                };
                g.state
                    .linked_choices
                    .get_or_insert_default()
                    .links
                    .push(link);
                Some(fresh)
            } else {
                None
            };
            g.move_object(source, Zone::Graveyard);
            g.prepare_triggers();
            settle(&mut g);
            assert_eq!(
                g.object_view(old).zone,
                if copied { Zone::Exile } else { Zone::Hand }
            );
            if let Some(fresh) = fresh {
                assert_eq!(g.object_view(fresh).zone, Zone::Hand);
                assert_eq!(g.object_view(fresh).controller, p.other());
            }
        }
    }
}

#[test]
fn prohibited_counter_placement_skips_amount_replacements_but_wither_damage_is_dealt() {
    let _scope = fixture_rules::activate(&[
        (card("Ghost Vacuum"), &BARRIER),
        (card("Short Bow"), &DOUBLE),
        (card("Swiftfoot Boots"), &ADD),
    ]);
    for p in [Player::P0, Player::P1] {
        for wither in [false, true] {
            let mut g = scenario(p);
            let target = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
            let barrier = put(&mut g, p, "Ghost Vacuum", Zone::Battlefield);
            let double = put(&mut g, p, "Short Bow", Zone::Battlefield);
            put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
            if wither {
                let dealer = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
                g.grant_keyword_effects(
                    &[dealer],
                    g.object_ref(dealer),
                    Keywords::WITHER.union(Keywords::LIFELINK),
                );
                g.apply_damage_batch(&[DamageEvent {
                    source: g.damage_source(dealer),
                    target: Target::Card(target),
                    amount: 2,
                    combat: false,
                    preventable: true,
                }]);
            } else {
                g.effect_counter(
                    target,
                    CounterKind::PlusOne,
                    1,
                    replacements::ResumeMode::Pending,
                );
            }
            assert!(!g.advance_replacements(false));
            assert!(g.state.replacements.is_none());
            assert_eq!(g.counter_count(target, CounterKind::PlusOne), 0);
            assert_eq!(g.counter_count(target, CounterKind::MinusOne), 0);
            assert_eq!(g.object_view(target).damage, 0);
            assert_eq!(
                g.state.players[p.other().index()].life,
                if wither { 22 } else { 20 }
            );
            g.move_object(barrier, Zone::Graveyard);
            g.effect_counter(
                target,
                CounterKind::PlusOne,
                1,
                replacements::ResumeMode::Pending,
            );
            assert!(g.advance_replacements(false));
            let choice = g.observe(p).replacement_choice.unwrap();
            assert_eq!(choice.effects.len(), 2);
            assert_eq!(g.actor(), Some(p));
            let source = g.object_ref(double);
            owned(&mut g, Action::ChooseReplacement { source, ability: 0 });
            assert!(g.state.replacements.is_none());
            assert_eq!(g.counter_count(target, CounterKind::PlusOne), 3);
        }
    }
}

const RELATIVE_COUNTER_BARRIER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PermanentCounterKindProhibition {
            kinds: 1,
            kind: CounterKind::PlusOne,
            relation: CastRelation::Opponent,
        }],
    }],
    ..CardRules::EMPTY
};

const MIXED_ENTRY_COUNTERS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::FixedCounters(&[
                (CounterKind::PlusOne, 1),
                (CounterKind::Charge, 1),
            ]),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn opposing_creature_counter_ban_filters_mixed_and_entry_batches() {
    let _scope = fixture_rules::activate(&[
        (card("Ghost Vacuum"), &RELATIVE_COUNTER_BARRIER),
        (card("Grizzly Bears"), &MIXED_ENTRY_COUNTERS),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let target = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        game.add_counter(target, CounterKind::PlusOne, 1);
        let opposing = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut game, player, "Treasure Map", Zone::Battlefield);
        let barrier = put(&mut game, player.other(), "Ghost Vacuum", Zone::Battlefield);
        let amount = Counters::of(CounterKind::PlusOne, 2).with(CounterKind::Charge, 1);
        let placements = [target, opposing, artifact]
            .into_iter()
            .map(|id| (game.object_ref(id), amount.clone()))
            .collect();
        game.effect_counters(placements, replacements::ResumeMode::Pending);
        assert!(!game.advance_replacements(false));
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), 1);
        assert_eq!(game.counter_count(target, CounterKind::Charge), 1);
        for unaffected in [opposing, artifact] {
            assert_eq!(game.counter_count(unaffected, CounterKind::PlusOne), 2);
            assert_eq!(game.counter_count(unaffected, CounterKind::Charge), 1);
        }

        let entrant = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, entrant, None);
        settle(&mut game);
        assert!(game.on_battlefield(entrant));
        assert_eq!(game.counter_count(entrant, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(entrant, CounterKind::Charge), 1);

        game.record_control(game.object_ref(barrier), player, None);
        game.effect_counter(
            target,
            CounterKind::PlusOne,
            1,
            replacements::ResumeMode::Pending,
        );
        game.effect_counter(
            opposing,
            CounterKind::PlusOne,
            1,
            replacements::ResumeMode::Pending,
        );
        assert!(!game.advance_replacements(false));
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), 2);
        assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 2);
    }
}

#[test]
fn opposing_creature_counter_ban_keeps_damage_prevention() {
    let _scope = fixture_rules::activate(&[(card("Ghost Vacuum"), &RELATIVE_COUNTER_BARRIER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let goat = put(&mut game, player, "Stormwild Capridor", Zone::Battlefield);
    put(&mut game, player.other(), "Ghost Vacuum", Zone::Battlefield);
    let spell = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(goat)));
    settle(&mut game);
    assert!(game.on_battlefield(goat));
    assert_eq!(game.object_view(goat).damage, 0);
    assert_eq!(game.counter_count(goat, CounterKind::PlusOne), 0);
}

#[test]
fn opposing_creature_counter_ban_blocks_only_matching_activation_cost() {
    const COUNTER_COST: ActivatedAbility = ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
        sorcery: false,
        once_per_turn: false,
    };
    const TWO_COSTS: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[COUNTER_COST, COUNTER_COST],
        extras: &CardExtras {
            activation_put_counters: &[(0, CounterKind::PlusOne, 1), (1, CounterKind::Charge, 1)],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (card("Ghost Vacuum"), &RELATIVE_COUNTER_BARRIER),
        (card("Hill Giant"), &TWO_COSTS),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let barrier = put(&mut game, player.other(), "Ghost Vacuum", Zone::Battlefield);
    let alternate = |action: &Action, slot| matches!(action, Action::Activate { card, ability, .. } | Action::AnnounceActivate { card, ability, .. } if *card == source && *ability == slot);
    assert!(
        !game
            .legal_actions()
            .iter()
            .any(|action| alternate(action, 0))
    );
    assert!(
        game.legal_actions()
            .iter()
            .any(|action| alternate(action, 1))
    );
    game.move_object(barrier, Zone::Graveyard);
    assert!(
        game.legal_actions()
            .iter()
            .any(|action| alternate(action, 0))
    );
}
