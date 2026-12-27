//! Shared Dominaria blue and multicolor behavior played through public actions.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn play_available(game: &Game, wanted: CardId) -> bool {
    game.legal_actions().iter().any(|action| {
        matches!(action, Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == wanted)
    })
}

const HISTORIC_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CastTiming(0, CastFilter::Historic),
            StaticAbilityFragment::CannotBeBlockedAfterHistoricCast,
        ],
    }],
    extras: &CardExtras {
        cast_timing_grants: &[CastFilter::Historic],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Historic,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn historic_cast_uses_one_live_union_across_timing_triggers_and_combat() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HISTORIC_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player.other());
        let provider = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let artifact = put(&mut game, player, "The Irencrag", Zone::Hand);
        let saga = put(&mut game, player, "The Modern Age", Zone::Hand);
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Hand);
        let blocked = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        act(&mut game, Action::Pass);

        assert!(play_available(&game, artifact));
        assert!(play_available(&game, saga));
        assert!(!play_available(&game, ordinary));
        let before = game.state.players[player.index()].cards_drawn_this_turn;
        cast(&mut game, artifact, None);
        assert_eq!(game.state.stack.len(), 2);
        pass_pair(&mut game);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            before + 1
        );
        pass_pair(&mut game);
        assert_eq!(
            game.state.objects[artifact as usize].zone,
            Zone::Battlefield
        );
        assert!(
            game.state.players[player.index()]
                .turn_facts
                .historic_spell_cast
        );
        assert!(
            !game.state.players[player.other().index()]
                .turn_facts
                .historic_spell_cast
        );

        game.move_object(provider, Zone::Graveyard);
        if game.actor() != Some(player) {
            act(&mut game, Action::Pass);
        }
        assert!(!play_available(&game, saga));

        // A new incarnation can use the spell history accumulated before it entered.
        let runner = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        game.state.active = player;
        game.state.step = Step::Blockers;
        assert!(!game.can_block_pair(blocked, runner));
        game.state.players[player.index()].turn_facts = Default::default();
        assert!(game.can_block_pair(blocked, runner));
    }
}

const HISTORIC_LIBRARY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionSpec {
            look: 4,
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Historic,
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomRandom,
        })],
    ),
    ..CardRules::EMPTY
};

#[test]
fn historic_library_filter_keeps_eligibility_private_and_accepts_legendary_land() {
    let spell_definition = card("Opt");
    let _rules = fixture_rules::activate(&[(spell_definition, &HISTORIC_LIBRARY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, spell_definition, Zone::Hand);
        let land = put(&mut game, player, "Boseiju, Who Endures", Zone::Library);
        let artifact = put(&mut game, player, "The Irencrag", Zone::Library);
        let saga = put(&mut game, player, "The Modern Age", Zone::Library);
        let blank = put(&mut game, player, "Hill Giant", Zone::Library);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let view = game.observe(player).library_selection.unwrap();
        assert_eq!(view.candidates.len(), 3);
        for id in [land, artifact, saga] {
            assert!(view.candidates.contains(&game.object_ref(id)));
        }
        assert!(game.observe(player.other()).library_selection.is_none());
        reject(&mut game, Action::SelectLibrary { card: blank });
        act(&mut game, Action::SelectLibrary { card: land });
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        assert_eq!(game.state.objects[land as usize].zone, Zone::Hand);
        assert_eq!(game.state.objects[artifact as usize].zone, Zone::Library);
        assert!(
            !game.state.players[player.index()]
                .turn_facts
                .historic_spell_cast
        );
    }
}

const HISTORIC_HAND_FILTER: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 0,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

const HISTORIC_DISCARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::FilteredCost {
                    action: CostAction::Discard,
                    any: &[CostMatch::Historic],
                },
                filter: HISTORIC_HAND_FILTER,
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutHandFiltered {
            filter: SearchFilter::Historic,
            skip: 0,
        }],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn historic_discard_proposal_and_private_hand_entry_share_eligibility() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HISTORIC_DISCARD)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Hand);
        let activate = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        reject(&mut game, activate.clone());
        let land = put(&mut game, player, "Boseiju, Who Endures", Zone::Hand);
        let artifact = put(&mut game, player, "The Irencrag", Zone::Hand);
        act(&mut game, activate);
        let object = game.object_ref(land);
        for _ in 0..12 {
            if game.state.announcing.is_none() {
                break;
            }
            choose(&mut game, |action| match action {
                Action::Discard { card } => *card == land,
                Action::ChooseAdditionalCost { object: offered } => *offered == object,
                Action::BeginOrderedCosts
                | Action::ChooseActivationCost { .. }
                | Action::FinishAdditionalCostGroup
                | Action::PayCosts { .. } => true,
                _ => false,
            });
        }
        assert_eq!(game.state.objects[land as usize].zone, Zone::Graveyard);
        pass_pair(&mut game);
        assert!(game.observe(player.other()).effect_choice.is_none());
        let ordinary = game.object_ref(ordinary);
        reject(&mut game, Action::PutHandPermanent { object: ordinary });
        let object = game.object_ref(artifact);
        act(&mut game, Action::PutHandPermanent { object });
        assert_eq!(
            game.state.objects[artifact as usize].zone,
            Zone::Battlefield
        );
        assert!(
            !game.state.players[player.index()]
                .turn_facts
                .historic_spell_cast
        );
    }
}

const FREE_HAND_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastFilteredHandFree(CastFilter::Any)],
    ),
    ..CardRules::EMPTY
};

const LEGENDARY_SUNDERING: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::ExtraTurnForTargetPlayer { group: 0 },
            Instruction::ReturnAllTargetsToHand,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1,
                ..HISTORIC_HAND_FILTER
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn set_legendary(game: &mut Game, id: CardId, legendary: bool) {
    let mut recipe = CopyRecipe::new(game.state.objects[id as usize].card);
    recipe.overrides = Some(CopyOverrides {
        legendary: Some(legendary),
        ..CopyOverrides::NONE
    });
    game.set_copy_recipe(game.object_ref(id), recipe);
}

#[test]
fn legendary_cast_gate_checks_qualified_permanents_before_free_cast_and_payment() {
    let legendary_spell = card("Divination");
    let free_spell = card("Opt");
    let _rules = fixture_rules::activate(&[
        (legendary_spell, &LEGENDARY_SUNDERING),
        (free_spell, &FREE_HAND_CAST),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, legendary_spell, Zone::Hand);
        set_legendary(&mut game, spell, true);
        let _artifact = put(&mut game, player, "The Irencrag", Zone::Battlefield);
        let walker = put(
            &mut game,
            player,
            "Jace, Wielder of Mysteries",
            Zone::Battlefield,
        );
        game.add_counter(walker, CounterKind::Loyalty, 4);
        set_legendary(&mut game, walker, false);
        let opponent = player.other();
        let other_legend = put(
            &mut game,
            opponent,
            "Jhoira, Ageless Innovator",
            Zone::Battlefield,
        );
        reject(&mut game, Action::AnnounceCast { card: spell });

        let free = spawn(&mut game, player, free_spell, Zone::Hand);
        cast(&mut game, free, None);
        pass_pair(&mut game);
        let object = game.object_ref(spell);
        let offer = Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        };
        reject(&mut game, offer.clone());
        act(&mut game, Action::FinishResolutionCasts);

        let only_legend = put(
            &mut game,
            player,
            "Najal, the Storm Runner",
            Zone::Battlefield,
        );
        let free = spawn(&mut game, player, free_spell, Zone::Hand);
        cast(&mut game, free, None);
        pass_pair(&mut game);
        act(&mut game, offer);
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(opponent),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(other_legend),
            },
        );
        for _ in 0..16 {
            if game.state.announcing.is_none() {
                break;
            }
            choose(&mut game, |action| match action {
                Action::ChooseAdditionalCost { object } => object.card == only_legend,
                Action::BeginOrderedCosts
                | Action::ChooseActivationCost { .. }
                | Action::FinishAdditionalCostGroup
                | Action::FinishTargets
                | Action::PayCosts { .. } => true,
                _ => false,
            });
        }
        assert!(game.state.announcing.is_none());
        assert_eq!(
            game.state.objects[only_legend as usize].zone,
            Zone::Graveyard
        );
        if game
            .legal_actions()
            .contains(&Action::FinishResolutionCasts)
        {
            act(&mut game, Action::FinishResolutionCasts);
        }
        pass_pair(&mut game);
        assert_eq!(game.state.objects[spell as usize].zone, Zone::Exile);
        assert_eq!(game.state.objects[other_legend as usize].zone, Zone::Hand);
        let turns = game.observe(player).turn_schedule.unwrap();
        assert_eq!(turns.pending.last().unwrap().player, opponent);
    }
}

const LEGENDARY_MASS_RETURN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnedGraveyardLegendaryPermanents],
    ),
    ..CardRules::EMPTY
};

#[test]
fn legendary_bulk_return_includes_lands_and_leaves_nonpermanent_or_foreign_cards() {
    let spell_definition = card("Divination");
    let _rules = fixture_rules::activate(&[(spell_definition, &LEGENDARY_MASS_RETURN)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, spell_definition, Zone::Hand);
        let legend = put(
            &mut game,
            player,
            "Jhoira, Ageless Innovator",
            Zone::Graveyard,
        );
        let land = put(&mut game, player, "Boseiju, Who Endures", Zone::Graveyard);
        let ordinary = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let foreign = put(&mut game, player.other(), "The Irencrag", Zone::Graveyard);
        let sorcery = put(&mut game, player, "Divination", Zone::Graveyard);
        set_legendary(&mut game, sorcery, true);
        cast(&mut game, spell, None);
        settle(&mut game);
        for object in [legend, land] {
            assert_eq!(game.state.objects[object as usize].zone, Zone::Battlefield);
        }
        for object in [ordinary, foreign, sorcery] {
            assert_eq!(game.state.objects[object as usize].zone, Zone::Graveyard);
        }
    }
}

const SUBTYPE_MULTIPLIER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledCreatureTypeEntry(CreatureType::printed(
                "Wizard",
            )),
            condition: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

const ENTRY_DRAW: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn wizard_entry_multiplies_controlled_source_once_per_provider() {
    let wizard = card("Murmuring Mystic");
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &SUBTYPE_MULTIPLIER),
        (wizard, &ENTRY_DRAW),
        (Card::HillGiant, &ENTRY_DRAW),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        spawn(
            &mut game,
            player.other(),
            Card::GrizzlyBears,
            Zone::Battlefield,
        );
        for (identity, expected) in [(wizard, 3), (Card::HillGiant, 1)] {
            let entrant = spawn(&mut game, player, identity, Zone::Hand);
            cast(&mut game, entrant, None);
            pass_pair(&mut game);
            let before = game.state.players[player.index()].cards_drawn_this_turn;
            for _ in 0..24 {
                if game.state.stack.is_empty() && game.state.pending == Pending::Priority {
                    break;
                }
                choose(&mut game, |action| {
                    matches!(action, Action::Pass | Action::PutTrigger { .. })
                });
            }
            assert_eq!(
                game.state.players[player.index()].cards_drawn_this_turn - before,
                expected
            );
        }
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
    }
}

const LOYALTY_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerLoyaltyTwice],
    }],
    ..CardRules::EMPTY
};

const SIMPLE_WALKER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            loyalty: Some(1),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn loyalty_grant_caps_at_two_and_ends_when_enablers_depart() {
    let walker = card("Jace, Wielder of Mysteries");
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LOYALTY_PROVIDER),
        (walker, &SIMPLE_WALKER),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let first = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let last = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let id = spawn(&mut game, player, walker, Zone::Battlefield);
        game.add_counter(id, CounterKind::Loyalty, 3);
        let activate = |game: &mut Game| {
            choose(game, |action| {
                matches!(action, Action::AnnounceActivate { card, ability: 0, .. }
                    | Action::Activate { card, ability: 0, .. } if *card == id)
            });
            if game.state.announcing.is_some() {
                pay(game);
            }
            settle(game);
        };
        activate(&mut game);
        game.move_object(first, Zone::Graveyard);
        let mut no_provider = game.clone();
        no_provider.move_object(last, Zone::Graveyard);
        assert!(!no_provider.legal_actions().iter().any(|action| {
            matches!(action, Action::AnnounceActivate { card, .. } | Action::Activate { card, .. } if *card == id)
        }));
        spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        activate(&mut game);
        assert_eq!(game.counter_count(id, CounterKind::Loyalty), 5);
        assert!(!game.legal_actions().iter().any(|action| {
            matches!(action, Action::AnnounceActivate { card, .. } | Action::Activate { card, .. } if *card == id)
        }));
    }
}

const FIRESPELL_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ControlledInstantSorceryColorKeywords {
                colors: 1 << ChoiceColor::Red.index(),
                keywords: Keywords::LIFELINK,
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LifeGainedFromWhiteInstantSorcery,
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn red_white_spell_lifelink_and_direct_gain_are_two_observed_events() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FIRESPELL_OBSERVER)]);
    for player in [Player::P0, Player::P1] {
        let mut base = scenario(player);
        let source = spawn(&mut base, player, Card::GrizzlyBears, Zone::Battlefield);
        let helix = put(&mut base, player, "Lightning Helix", Zone::Hand);
        cast(&mut base, helix, Some(Target::Player(player.other())));

        let mut departed = base.clone();
        departed.move_object(source, Zone::Graveyard);
        settle(&mut departed);
        assert_eq!(departed.state.players[player.index()].life, 23);
        assert_eq!(
            departed.state.players[player.index()].cards_drawn_this_turn,
            0
        );

        for _ in 0..24 {
            if base.state.stack.is_empty() && base.state.pending == Pending::Priority {
                break;
            }
            choose(&mut base, |action| {
                matches!(action, Action::Pass | Action::PutTrigger { .. })
            });
        }
        assert_eq!(base.state.players[player.index()].life, 26);
        assert_eq!(base.state.players[player.other().index()].life, 17);
        assert_eq!(base.state.players[player.index()].cards_drawn_this_turn, 2);
    }
}

const EGG_RETURN: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfDeathWithCounters {
            kind: CounterKind::Egg,
            amount: 3,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ExiledWithCounterAtOwnersUpkeep(CounterKind::Egg),
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveExileSourceCounterThenReturn(
            CounterKind::Egg,
        )],
    }],
    ..CardRules::EMPTY
};

#[test]
fn countered_death_exile_returns_only_the_exact_card_at_its_owners_upkeep() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &EGG_RETURN)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        game.state.objects[creature as usize].controller = opponent;
        let kill = spawn(&mut game, opponent, Card::Shock, Zone::Hand);
        cast(&mut game, kill, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(game.state.objects[creature as usize].zone, Zone::Exile);
        assert_eq!(game.counter_count(creature, CounterKind::Egg), 3);
        game.begin_step(Step::Upkeep);
        assert!(game.state.pending_triggers.is_empty());

        game.state.active = player;
        for expected in [2, 1, 0] {
            game.begin_step(Step::Upkeep);
            assert_eq!(game.state.pending_triggers.len(), 1);
            game.give_priority();
            game.prepare_triggers();
            assert_eq!(game.state.stack.len(), 1);
            if expected == 2 {
                let mut stale = game.clone();
                stale.move_object(creature, Zone::Graveyard);
                stale.move_object(creature, Zone::Exile);
                stale.add_counter(creature, CounterKind::Egg, 1);
                settle(&mut stale);
                assert_eq!(stale.state.objects[creature as usize].zone, Zone::Exile);
                assert_eq!(stale.counter_count(creature, CounterKind::Egg), 1);
            }
            settle(&mut game);
            assert_eq!(game.counter_count(creature, CounterKind::Egg), expected);
        }
        assert_eq!(
            game.state.objects[creature as usize].zone,
            Zone::Battlefield
        );
        assert_eq!(game.state.objects[creature as usize].controller, player);
    }
}

const RONA_LINKS: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LinkedExilePaidCastAnyOwner(
            CastFilter::Any,
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopLibraryRememberLinked {
            players: PlayerSet::Controller,
            amount: AmountValue::Fixed(2),
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn linked_paid_cast_follows_source_control_without_allowing_land_play() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &RONA_LINKS)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Opt", Zone::Library);
        let land = spawn(&mut game, player, Card::Island, Zone::Library);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        let reference = game.object_ref(source);
        let spell_ref = game.object_ref(spell);
        let announce = Action::AnnounceLinkedPaid {
            object: spell_ref,
            source: reference,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        assert!(game.legal_actions().contains(&announce));
        reject(&mut game, Action::PlayLand { card: land });
        game.state.objects[source as usize].controller = opponent;
        reject(&mut game, announce.clone());
        act(&mut game, Action::Pass);
        assert!(game.legal_actions().contains(&announce));
        act(&mut game, announce);
        pay(&mut game);
        let packet = game.state.stack.last().unwrap();
        assert_eq!(packet.controller, opponent);
        assert_eq!(game.state.objects[spell as usize].owner, player);
    }
}

const EXACT_RECOVERY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ReturnOwnGraveyardKindsEnteredThisTurnToHand(1)],
    ),
    ..CardRules::EMPTY
};

#[test]
fn exact_recovery_returns_only_current_own_creature_arrivals() {
    let recovery = card("Opt");
    let _rules = fixture_rules::activate(&[(recovery, &EXACT_RECOVERY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let old = spawn(&mut game, player, Card::GrizzlyBears, Zone::Graveyard);
        let recent = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
        let foreign = spawn(&mut game, player.other(), Card::GrizzlyBears, Zone::Hand);
        let noncreature = spawn(&mut game, player, Card::Shock, Zone::Hand);
        for card in [recent, foreign, noncreature] {
            game.move_object(card, Zone::Graveyard);
        }
        let effect = spawn(&mut game, player, recovery, Zone::Hand);
        cast(&mut game, effect, None);
        settle(&mut game);
        assert_eq!(game.state.objects[recent as usize].zone, Zone::Hand);
        for card in [old, foreign, noncreature] {
            assert_eq!(game.state.objects[card as usize].zone, Zone::Graveyard);
        }
    }
}

const RETAINED_SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AddTurnRetainedManaSplitScaled {
            first: ChoiceColor::Red,
            second: ChoiceColor::Green,
            amount: AmountValue::Fixed(5),
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn split_mana_keeps_only_the_chosen_mana_colors_through_the_turn() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &RETAINED_SPLIT)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let spell = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let split = Action::ChooseMana {
            production: [0, 0, 0, 2, 3, 0],
        };
        reject(
            &mut game,
            Action::ChooseMana {
                production: [0, 0, 0, 2, 4, 0],
            },
        );
        act(&mut game, split);
        game.clear_step_mana(false, true);
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 2, 3, 0]);
        game.clear_step_mana(false, false);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    }
}

const WHITE_ASSIGNED_DAMAGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
        ]),
        &[Instruction::CreaturePowerDamageBatch {
            source: 0,
            recipients: CreaturePowerDamageRecipients::TargetGroup(1),
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opponents_white_spell_causes_gain_from_our_lifelink_creature() {
    let strike = card("Defiant Strike");
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FIRESPELL_OBSERVER),
        (strike, &WHITE_ASSIGNED_DAMAGE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(opponent);
        spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let dealer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let white = spawn(&mut game, opponent, strike, Zone::Hand);
        announce(
            &mut game,
            white,
            &[Target::Card(dealer), Target::Player(opponent)],
        );
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.state.players[opponent.index()].life, 19);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}

const ABILITY_PROTECTED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeTargetedByOpposingAbilities],
    }],
    ..CardRules::EMPTY
};

const CREATURE_TARGETER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost::ZERO,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[Instruction::Tap],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn protection_from_opposing_abilities_allows_own_abilities_and_opposing_spells() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &ABILITY_PROTECTED),
        (Card::HillGiant, &CREATURE_TARGETER),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let protected = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        let own_ability = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let opposing_ability = spawn(&mut game, opponent, Card::HillGiant, Zone::Battlefield);
        let target = Target::Card(protected);
        let direct = |action: &Action, source| {
            matches!(action, Action::Activate { card, target: Some(found), .. }
                if *card == source && *found == target)
        };
        let announce = |source| Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let own = game
            .legal_actions()
            .iter()
            .any(|action| direct(action, own_ability));
        let mut own_choice = game.clone();
        if own_choice.legal_actions().contains(&announce(own_ability)) {
            act(&mut own_choice, announce(own_ability));
            assert!(
                own_choice
                    .legal_actions()
                    .contains(&Action::ChooseTarget { target })
            );
        } else {
            assert!(own);
        }
        act(&mut game, Action::Pass);
        assert!(
            !game
                .legal_actions()
                .iter()
                .any(|action| direct(action, opposing_ability))
        );
        let mut enemy_choice = game.clone();
        if enemy_choice
            .legal_actions()
            .contains(&announce(opposing_ability))
        {
            act(&mut enemy_choice, announce(opposing_ability));
            reject(&mut enemy_choice, Action::ChooseTarget { target });
        }
        let shock = spawn(&mut game, opponent, Card::Shock, Zone::Hand);
        cast(&mut game, shock, Some(target));
        settle(&mut game);
        assert_eq!(game.state.objects[protected as usize].zone, Zone::Graveyard);
    }
}

const SCOPED_CAST_COPY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::InstantSorceryCastThisTurn,
                ability: 1,
                once: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCapturedSpell {
                count: SpellCopyCount::One,
                retarget: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn turn_callback_copies_only_actual_instant_sorcery_casts_until_turn_end() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &SCOPED_CAST_COPY)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, Card::GrizzlyBears, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        game.move_object(source, Zone::Graveyard);
        let permanent = spawn(&mut game, player, Card::HillGiant, Zone::Hand);
        cast(&mut game, permanent, None);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        let shock = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, shock, Some(Target::Player(player.other())));
        assert_eq!(game.state.stack.len(), 2);
        pass_pair(&mut game);
        assert!(game.state.stack.last().unwrap().is_copy);
        settle(&mut game);
        assert_eq!(game.state.players[player.other().index()].life, 16);

        game.expire_next_turn_callbacks();
        let shock = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, shock, Some(Target::Player(player.other())));
        assert_eq!(game.state.stack.len(), 1);
    }
}

#[test]
fn a_wide_legendary_cast_menu_checks_the_board_once_per_immutable_traversal() {
    let player = Player::P0;
    let legendary_spell = card("Divination");
    for scale in [10, 60] {
        let mut game = scenario(player);
        for _ in 0..scale {
            spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
            let spell = spawn(&mut game, player, legendary_spell, Zone::Hand);
            set_legendary(&mut game, spell, true);
        }
        Game::take_legendary_cast_scan_rows();
        let menu = game.legal_actions();
        assert!(
            !menu
                .iter()
                .any(|action| matches!(action, Action::Cast { .. } | Action::AnnounceCast { .. }))
        );
        assert_eq!(
            Game::take_legendary_cast_scan_rows(),
            game.state.objects.len()
        );

        let last_legend = put(
            &mut game,
            player,
            "Jhoira, Ageless Innovator",
            Zone::Battlefield,
        );
        assert!(
            game.legal_actions()
                .iter()
                .any(|action| matches!(action, Action::Cast { .. } | Action::AnnounceCast { .. }))
        );
        game.move_object(last_legend, Zone::Graveyard);
        assert!(
            !game
                .legal_actions()
                .iter()
                .any(|action| matches!(action, Action::Cast { .. } | Action::AnnounceCast { .. }))
        );
    }
}

const EACH_GRAVEYARD_LANDS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnOwnGraveyardLands,
            players: PlayerSet::Each,
            filter: HISTORIC_HAND_FILTER,
            amount: 2,
            optional_skip: None,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_player_returns_as_many_lands_as_required_apnap_in_one_entry_batch() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &EACH_GRAVEYARD_LANDS)]);
    for active in [Player::P0, Player::P1] {
        let other = active.other();
        let mut game = scenario(active);
        // The nonactive player controls the spell, but the active player picks first.
        let spell = spawn(&mut game, other, Card::Shock, Zone::Hand);
        let first = put(&mut game, active, "Temple Garden", Zone::Graveyard);
        let second = put(&mut game, active, "Forest", Zone::Graveyard);
        let third = put(&mut game, active, "Plains", Zone::Graveyard);
        let foreign = put(&mut game, other, "Island", Zone::Graveyard);
        let other_card = put(&mut game, other, "Hill Giant", Zone::Graveyard);
        act(&mut game, Action::Pass);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        let choose_grave = |game: &Game, id| Action::SelectLand {
            object: game.object_ref(id),
        };

        assert_eq!(game.actor(), Some(active));
        let quota = game.observe(active).effect_choice.unwrap().required;
        assert_eq!((quota[active.index()], quota[other.index()]), (2, 1));
        reject(&mut game, Action::FinishLandSelection);
        let wrong_owner = choose_grave(&game, foreign);
        reject(&mut game, wrong_owner);
        let first_choice = choose_grave(&game, first);
        act(&mut game, first_choice.clone());
        reject(&mut game, first_choice);
        let second_choice = choose_grave(&game, second);
        act(&mut game, second_choice);
        assert_eq!(game.actor(), Some(other));
        let nonland = choose_grave(&game, other_card);
        reject(&mut game, nonland);
        for id in [first, second, third, foreign] {
            assert_eq!(game.state.objects[id as usize].zone, Zone::Graveyard);
        }
        let only_other = choose_grave(&game, foreign);
        act(&mut game, only_other);
        let batch = game.state.entry_batch.as_ref().unwrap();
        let origins = batch
            .moves
            .iter()
            .map(|movement| (movement.before.id, movement.controller))
            .collect::<std::collections::BTreeSet<_>>();
        let expected =
            std::collections::BTreeSet::from([(first, active), (second, active), (foreign, other)]);
        assert_eq!(origins, expected);
        choose(&mut game, |action| {
            matches!(action, Action::ChooseEntryLife { .. })
        });
        for (id, owner) in [(first, active), (second, active), (foreign, other)] {
            assert_eq!(game.state.objects[id as usize].zone, Zone::Battlefield);
            assert_eq!(game.state.objects[id as usize].controller, owner);
        }
        assert_eq!(game.state.objects[third as usize].zone, Zone::Graveyard);
    }
}

const WHITE_SACRIFICE_COST: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1,
                ..HISTORIC_HAND_FILTER
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn white_spell_sacrifice_replacement_can_cause_opponent_life_gain_during_casting() {
    let white = card("Defiant Strike");
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &FIRESPELL_OBSERVER),
        (white, &WHITE_SACRIFICE_COST),
    ]);
    for caster in [Player::P0, Player::P1] {
        let observer = caster.other();
        let mut game = scenario(caster);
        spawn(&mut game, observer, Card::GrizzlyBears, Zone::Battlefield);
        put(
            &mut game,
            observer,
            "The Darkness Crystal",
            Zone::Battlefield,
        );
        let victim = put(&mut game, caster, "Hill Giant", Zone::Battlefield);
        let spell = spawn(&mut game, caster, white, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        for _ in 0..16 {
            if game.state.announcing.is_none() {
                break;
            }
            choose(&mut game, |action| match action {
                Action::ChooseAdditionalCost { object } => object.card == victim,
                Action::BeginOrderedCosts
                | Action::ChooseCastCost { .. }
                | Action::FinishAdditionalCostGroup
                | Action::PayCosts { .. } => true,
                _ => false,
            });
        }
        assert_eq!(game.state.objects[victim as usize].zone, Zone::Exile);
        assert_eq!(game.state.players[observer.index()].life, 22);
        assert_eq!(game.state.objects[spell as usize].zone, Zone::Stack);
        settle(&mut game);
        assert_eq!(
            game.state.players[observer.index()].cards_drawn_this_turn,
            1
        );
    }
}

const LEGENDARY_AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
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
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::AttachedLegendary],
    }],
    ..CardRules::EMPTY
};

#[test]
fn legendary_queries_scan_attachment_and_animation_sources_once_per_world() {
    use ability_world::{CharacteristicWorld, ManaInWorld};
    use characteristic_layers::{AnimationTypeMode, animation_view};

    let player = Player::P0;
    let legend_aura = card("Combat Research");
    let _rules = fixture_rules::activate(&[(legend_aura, &LEGENDARY_AURA)]);
    for scale in [12, 84] {
        let mut game = scenario(player);
        let mana = put(&mut game, player, "Candy Trail", Zone::Battlefield);
        let animation = AnimationSpec {
            artifact: false,
            creature_types: AnimationCreatureTypes::Unchanged,
            base: None,
            keywords: Keywords::NONE,
            duration: AnimationDuration::EndOfTurn,
        };
        let mut ordinary = Vec::new();
        for _ in 0..scale {
            let creature = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
            let aura = put(&mut game, player.other(), "Pacifism", Zone::Battlefield);
            game.state.objects[aura as usize].attached_to = Some(game.object_ref(creature));
            let reference = game.object_ref(creature);
            let timestamp = game.next_role_timestamp();
            let form = animation_view(
                reference,
                timestamp,
                animation,
                AnimationTypeMode::PreserveCardTypes,
                None,
                game.state.turn,
            );
            game.state.roles.as_mut().unwrap().animations.push(form);
            ordinary.push(creature);
        }
        let blue = put(&mut game, player, "Cloudkin Seer", Zone::Battlefield);
        let aura = spawn(&mut game, player.other(), legend_aura, Zone::Battlefield);
        game.state.objects[aura as usize].attached_to = Some(game.object_ref(blue));
        let red = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        let red_reference = game.object_ref(red);
        let timestamp = game.next_role_timestamp();
        let mut form = animation_view(
            red_reference,
            timestamp,
            animation,
            AnimationTypeMode::AddLegendary,
            None,
            game.state.turn,
        );
        form.while_source_tapped = Some(game.object_ref(mana));
        game.state.roles.as_mut().unwrap().animations.push(form);

        let rows = game.state.attachment_sources.len()
            + game.state.roles.as_ref().unwrap().animations.len();
        Game::take_legendary_grant_rows();
        ability_evaluation::during_visit(&game, || {
            for _ in 0..2 {
                assert!(ordinary.iter().all(|&id| !game.legendary(id)));
                assert!(game.legendary(blue));
                assert!(!game.legendary(red));
            }
        });
        assert_eq!(Game::take_legendary_grant_rows(), rows);

        let production = |game: &Game| {
            ManaProduction::TapLegendaryCreatureOrPlaneswalkerColor
                .in_world_for_controller(game, mana, player)
        };
        assert_eq!(
            production(&game),
            ManaProduction::Choice {
                mask: (1 << ChoiceColor::Blue.index()) | (1 << ChoiceColor::Red.index()),
                amount: 1,
            }
        );
        assert_eq!(Game::take_legendary_grant_rows(), rows);

        game.move_object(aura, Zone::Exile);
        ability_evaluation::during_visit(&game, || {
            assert!(!game.legendary(blue));
            assert!(!game.legendary(red));
        });
        assert_eq!(
            production(&game),
            ManaProduction::Choice {
                mask: 1 << ChoiceColor::Red.index(),
                amount: 1,
            }
        );
    }
}

const KNIGHT_TAP_THRESHOLD: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            mana_component: true,
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapXPermanents,
                filter: SacrificeFilter {
                    kinds: 0,
                    other: true,
                    subtype: Some("Knight"),
                    ..HISTORIC_HAND_FILTER
                },
            }),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::PowerAtMostX {
            base: &TargetRule::Creature,
            x: None,
        })),
        program: &[Instruction::Destroy],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn knight_tap_threshold_keeps_all_raw_x_and_indexes_a_wide_funding_domain() {
    let source_identity = card("Knight of the Ebon Legion");
    let _rules = fixture_rules::activate(&[(source_identity, &KNIGHT_TAP_THRESHOLD)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, player, source_identity, Zone::Battlefield);
    let mut contributors = Vec::new();
    for _ in 0..72 {
        let knight = put(&mut game, player, "Cavalier of Dawn", Zone::Battlefield);
        game.state.objects[knight as usize].summoning_sick = true;
        contributors.push(knight);
    }
    let foreign = put(&mut game, opponent, "Cavalier of Dawn", Zone::Battlefield);
    let tapped = put(&mut game, player, "Cavalier of Dawn", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    let ordinary = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let mut targets = Vec::new();
    for power in 0..=82 {
        let target = spawn(&mut game, opponent, Card::GrizzlyBears, Zone::Battlefield);
        game.state.objects[target as usize].growth.power = power - 2;
        targets.push(target);
    }
    let trick = put(&mut game, opponent, "Giant Growth", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );

    let snapshot = game.snapshot();
    let mut interior = game.clone();
    act(&mut interior, Action::ChooseX { value: 37 });
    assert_eq!(interior.state.announcing.as_ref().unwrap().item.x, Some(37));
    assert_eq!(game.snapshot(), snapshot);
    assert_eq!(
        game.x_choice().unwrap().intervals,
        vec![XInterval {
            minimum: 0,
            maximum: 72
        }]
    );
    reject(&mut game, Action::ChooseX { value: 73 });
    let middle = Action::ChooseX { value: 36 };
    let menu = game.legal_actions();
    assert!(!menu.contains(&Action::ChooseX { value: 37 }));
    let index = menu.iter().position(|action| *action == middle).unwrap();
    let mut indexed = game.clone();
    indexed.restore(&snapshot).unwrap();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, middle);
    assert_eq!(game.snapshot(), indexed.snapshot());

    let target = targets[36];
    reject(
        &mut indexed,
        Action::ChooseTarget {
            target: Target::Card(targets[37]),
        },
    );
    act(
        &mut indexed,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut indexed);
    choose(&mut indexed, |action| {
        matches!(action, Action::ChooseCastCost { .. })
    });
    let pay_tap = |game: &Game, card| Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    for card in [source, foreign, tapped, ordinary] {
        let action = pay_tap(&indexed, card);
        reject(&mut indexed, action);
    }
    for &knight in &contributors[..36] {
        let action = pay_tap(&indexed, knight);
        act(&mut indexed, action);
    }
    assert!(indexed.object_view(source).tapped);
    for (index, &knight) in contributors.iter().enumerate() {
        assert_eq!(indexed.object_view(knight).tapped, index < 36);
    }
    let mut defeated = indexed.clone();
    settle(&mut defeated);
    assert_eq!(defeated.object_view(target).zone, Zone::Graveyard);

    act(&mut indexed, Action::Pass);
    cast(&mut indexed, trick, Some(Target::Card(target)));
    settle(&mut indexed);
    assert_eq!(indexed.object_view(target).zone, Zone::Battlefield);
    assert!(indexed.object_view(source).tapped);
}

const UNRELATED_LOYALTY_OBSERVATION_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NonbasicLandsEnterTapped],
    }],
    ..CardRules::EMPTY
};

const SELF_LOYALTY_WALKER: CardRules = CardRules {
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SourceLoyaltyTwice],
    }],
    ..SIMPLE_WALKER
};

#[test]
fn wide_loyalty_observation_scans_providers_once_per_player_and_world() {
    let walker = card("Jace, Wielder of Mysteries");
    let self_granted = card("Teferi, Time Raveler");
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LOYALTY_PROVIDER),
        (Card::HillGiant, &UNRELATED_LOYALTY_OBSERVATION_PROVIDER),
        (walker, &SIMPLE_WALKER),
        (self_granted, &SELF_LOYALTY_WALKER),
    ]);
    for scale in [12, 72] {
        let mut game = scenario(Player::P0);
        for player in [Player::P0, Player::P1] {
            for _ in 0..scale {
                spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
                let id = spawn(&mut game, player, walker, Zone::Battlefield);
                game.state.objects[id as usize].loyalty_usage.record_use();
            }
            spawn(&mut game, player, self_granted, Zone::Battlefield);
        }
        assert!(game.state.static_sources.len() >= scale * 2);
        let check = |game: &Game, granted_player, scans_by_viewer: [usize; 2]| {
            for viewer in [Player::P0, Player::P1] {
                Game::take_loyalty_grant_scans();
                let observation = game.observe(viewer);
                let mut counts = [0; 2];
                for row in observation
                    .objects
                    .iter()
                    .filter(|row| row.card == walker || row.card == self_granted)
                {
                    let own_permission = row.card == self_granted;
                    let granted = own_permission || granted_player == Some(row.controller);
                    let permissions =
                        granted.then(|| [Player::P0, Player::P1].map(|p| p == row.controller));
                    assert_eq!(row.loyalty_twice_allowed_for, permissions);
                    assert_eq!(
                        row.loyalty_uses_with_two_allowed,
                        granted.then_some(u8::from(!own_permission))
                    );
                    counts[row.controller.index()] += 1;
                }
                assert_eq!(counts, [scale + 1; 2]);
                assert_eq!(
                    Game::take_loyalty_grant_scans(),
                    scans_by_viewer[viewer.index()],
                );
            }
        };
        // Both viewers sample two controllers. The actor's menu has its own
        // scoped visit for priority and samples that controller once more.
        check(&game, None, [3, 2]);
        let oath = spawn(&mut game, Player::P0, Card::GrizzlyBears, Zone::Battlefield);
        check(&game, Some(Player::P0), [3, 2]);
        game.state.objects[oath as usize].controller = Player::P1;
        check(&game, Some(Player::P1), [3, 2]);
        game.remove_abilities_exact(
            &[game.object_ref(oath)],
            game.object_ref(oath),
            Player::P0,
            AnimationDuration::EndOfTurn,
        );
        check(&game, None, [3, 2]);
        game.move_object(oath, Zone::Graveyard);
        check(&game, None, [3, 2]);
        game.allow_controlled_planeswalker_loyalty_twice(Player::P0);
        check(&game, Some(Player::P0), [1, 1]);
    }
}
