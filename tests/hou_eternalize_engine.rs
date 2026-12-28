//! Played HOU graveyard-copy proof using admitted fixture cards.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const CREATURE_CARD: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 1,
    relation: 0,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const GRAVEYARD_ACTIVATION: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Graveyard,
    cost: ActivationCost {
        generic: 3,
        colored: [2, 0, 0, 0, 0, 0],
        mana_component: true,
        exile_self: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::CreateEternalizedSourceCopy],
    guard: ActivationGuard::Always,
    sorcery: true,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};
const CAT: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    activated: &[GRAVEYARD_ACTIVATION],
    ..CardRules::EMPTY
};
const MASS_COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: CREATURE_CARD,
            min: 0,
            max: usize::MAX,
        }),
        &[
            Instruction::TargetsExactlyX,
            Instruction::ExileGraveyardTargetsCopyAsZombies {
                require_exile: true,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SEARCH: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::May { skip: 1 },
                Instruction::Search(SearchSpec {
                    filter: SearchFilter::EmbalmOrEternalizeCreature,
                    maximum: 1,
                    destination: SearchDestination::Graveyard,
                    tapped: false,
                    reveal: false,
                }),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::ActivatedEmbalmOrEternalize,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};

fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn activation(source: CardId) -> Action {
    Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn pass_pair(game: &mut Game) {
    for _ in 0..2 {
        act(game, Action::Pass);
    }
}

fn copies(game: &Game, blueprint: Card) -> Vec<ObjectView> {
    game.observe(P)
        .objects
        .into_iter()
        .filter(|view| {
            view.card == blueprint
                && view.controller == P
                && view.zone == Zone::Battlefield
                && view.is_token()
        })
        .collect()
}

#[test]
fn paid_printed_graveyard_activation_creates_a_black_no_cost_copy_with_both_subtypes() {
    let cat = card("Savannah Lions");
    let _rules = fixture_rules::activate(&[(cat, &CAT)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, cat, Zone::Graveyard);
    let foreign = spawn(&mut game, P.other(), cat, Zone::Graveyard);
    reject(&mut game, activation(foreign));
    act(&mut game, activation(source));
    pay(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert!(copies(&game, cat).is_empty());
    let casts = game.state.players[P.index()].spells_cast_this_turn;
    settle(&mut game);

    let first_cohort = copies(&game, cat);
    let [created] = first_cohort.as_slice() else {
        panic!("expected a single copy");
    };
    assert_eq!(created.colors, 1 << ChoiceColor::Black.index());
    assert_eq!(stats(&game, created.id), (4, 4));
    assert!(created.has_subtype("Cat"));
    assert!(created.has_subtype("Zombie"));
    assert!(created.keywords.contains(Keywords::DOUBLE_STRIKE));
    assert_eq!(game.object_mana_value(created.id), 0);
    assert_eq!(game.state.players[P.index()].spells_cast_this_turn, casts);

    let rite = put(&mut game, P, "Rite of Replication", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: rite });
    act(&mut game, Action::ChooseKicker { pay: false });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(created.id),
        },
    );
    pay(&mut game);
    settle(&mut game);
    let twice = copies(&game, cat);
    assert_eq!(twice.len(), 2);
    for view in twice {
        assert_eq!(view.colors, 1 << ChoiceColor::Black.index());
        assert_eq!(stats(&game, view.id), (4, 4));
        assert_eq!(game.object_mana_value(view.id), 0);
        assert!(view.has_subtype("Cat") && view.has_subtype("Zombie"));
    }
}

#[test]
fn paid_double_x_copies_legal_exiled_creatures_as_black_zombies_with_printed_costs() {
    let mass_copy = card("Mass Manipulation");
    let _rules = fixture_rules::activate(&[(mass_copy, &MASS_COPY)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, mass_copy, Zone::Hand);
    let artifact = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let wrong_owner = put(&mut game, P.other(), "Grizzly Bears", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong_owner),
        },
    );
    for id in [artifact, bear] {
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
    pay(&mut game);

    let original_bear = game.object_ref(bear);
    let mut stale = game.clone();
    stale.move_object(bear, Zone::Exile);
    stale.move_object(bear, Zone::Graveyard);
    assert_ne!(stale.object_ref(bear), original_bear);
    settle(&mut stale);
    assert!(copies(&stale, card("Grizzly Bears")).is_empty());

    settle(&mut game);
    for (name, printed_value) in [("Gingerbrute", 1), ("Grizzly Bears", 2)] {
        let copies = copies(&game, card(name));
        let [created] = copies.as_slice() else {
            panic!("expected a copy of {name}");
        };
        assert_eq!(created.colors, 1 << ChoiceColor::Black.index());
        assert_eq!(stats(&game, created.id), (4, 4));
        assert!(created.has_subtype("Zombie"));
        assert!(!created.has_subtype("Bear"));
        assert!(!created.has_subtype("Golem"));
        assert_eq!(game.object_mana_value(created.id), printed_value);
        if name == "Gingerbrute" {
            assert_ne!(created.kinds & 16, 0);
            assert!(created.has_subtype("Food"));
            assert!(created.keywords.contains(Keywords::HASTE));
        }
    }
}

#[test]
fn distinct_zombie_recipes_arrive_together_and_observe_each_others_entry() {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::OtherSubtypeEntersYou("Zombie"),
            targets: TargetPlan::NONE,
            program: &[Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 1,
            }],
        }],
        ..CardRules::EMPTY
    };
    let mass = card("Mass Manipulation");
    let bear = card("Grizzly Bears");
    let mummy = card("Mummy Paramount");
    let _rules =
        fixture_rules::activate(&[(mass, &MASS_COPY), (bear, &OBSERVER), (mummy, &OBSERVER)]);
    let mut game = scenario(P);
    let copy = spawn(&mut game, P, mass, Zone::Hand);
    let targets = [
        spawn(&mut game, P, bear, Zone::Graveyard),
        spawn(&mut game, P, mummy, Zone::Graveyard),
    ];
    act(&mut game, Action::AnnounceCast { card: copy });
    act(&mut game, Action::ChooseX { value: 2 });
    for id in targets {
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
    pay(&mut game);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    for definition in [bear, mummy] {
        let cohort = copies(&game, definition);
        let [token] = cohort.as_slice() else {
            panic!("expected one copy of {definition:?}");
        };
        assert_eq!(stats(&game, token.id), (5, 5));
    }
}

#[test]
fn graveyard_copy_tutor_offers_only_a_printed_eligible_creature() {
    let tutor = card("Merfolk Looter");
    let cat = card("Savannah Lions");
    let _rules = fixture_rules::activate(&[(tutor, &SEARCH), (cat, &CAT)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, tutor, Zone::Hand);
    let eligible = spawn(&mut game, P, cat, Zone::Library);
    let ordinary_creature = put(&mut game, P, "Grizzly Bears", Zone::Library);
    let land = put(&mut game, P, "Island", Zone::Library);

    cast(&mut game, source, None);
    pass_pair(&mut game); // Resolve the creature and put its entry trigger on the stack.
    pass_pair(&mut game); // Resolve the entry trigger to the actual optional search.
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(
        !game
            .observe(P.other())
            .objects
            .iter()
            .any(|view| view.id == eligible)
    );
    reject(
        &mut game,
        Action::ChooseSearch {
            card: ordinary_creature,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: land });
    act(&mut game, Action::ChooseSearch { card: eligible });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(eligible).zone, Zone::Graveyard);
}

const GRANT_EMBALM: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(CREATURE_CARD)),
        program: &[Instruction::GrantEmbalmTargets],
        sorcery: false,
        ..GRAVEYARD_ACTIVATION
    }],
    ..CardRules::EMPTY
};

const NO_GRAVEYARD_EXILE: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeExiled],
    }],
    ..CardRules::EMPTY
};

const GIFT: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyardCreatureForZombieCopy,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 0,
                    nonland: false,
                    other: false,
                    source_only: false,
                    keywords: Keywords::NONE,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: Some(1),
            },
            Instruction::CreateRememberedCopiesWithKeywords(Keywords::HASTE),
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn committed_printed_eternalize_and_acquired_embalm_draw_before_the_copy_resolves() {
    let tutor = card("Merfolk Looter");
    let cat = card("Savannah Lions");
    let grantor = card("Swiftfoot Boots");
    let _rules =
        fixture_rules::activate(&[(tutor, &SEARCH), (cat, &CAT), (grantor, &GRANT_EMBALM)]);
    let mut game = scenario(P);
    let observer = spawn(&mut game, P, tutor, Zone::Battlefield);
    let original = spawn(&mut game, P, cat, Zone::Graveyard);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let boots = spawn(&mut game, P, grantor, Zone::Battlefield);
    let original_count = game.state.players[P.index()].cards_drawn_this_turn;

    act(&mut game, activation(original));
    assert_eq!(game.object_view(original).zone, Zone::Graveyard);
    assert_eq!(
        game.state.players[P.index()].cards_drawn_this_turn,
        original_count
    );
    pay(&mut game);
    assert_eq!(game.object_view(original).zone, Zone::Exile);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().id,
        observer
    );
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[P.index()].cards_drawn_this_turn,
        original_count + 1
    );
    assert!(copies(&game, cat).is_empty());
    settle(&mut game);

    act(&mut game, activation(boots));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.state.players[P.index()].cards_drawn_this_turn,
        original_count + 1
    );
    let granted = game
        .embalm_views()
        .unwrap()
        .into_iter()
        .find(|row| row.object.card == bear)
        .unwrap();
    act(
        &mut game,
        Action::AnnounceEmbalm {
            source: granted.object,
            acquisition: granted.acquisition,
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().id,
        observer
    );
    pass_pair(&mut game);
    assert_eq!(
        game.state.players[P.index()].cards_drawn_this_turn,
        original_count + 2
    );
    assert!(copies(&game, card("Grizzly Bears")).is_empty());
    settle(&mut game);
    assert_eq!(copies(&game, card("Grizzly Bears")).len(), 1);
}

#[test]
fn a_separate_zombie_copy_uses_the_legal_printed_target_even_when_exile_is_prevented() {
    const SINGLE_COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(CREATURE_CARD)),
            &[Instruction::ExileGraveyardTargetsCopyAsZombies {
                require_exile: false,
            }],
        ),
        ..CardRules::EMPTY
    };

    let copier = card("Raise Dead");
    let cage = card("Grafdigger's Cage");
    let _rules = fixture_rules::activate(&[(copier, &SINGLE_COPY), (cage, &NO_GRAVEYARD_EXILE)]);
    let mut game = scenario(P);
    let spell = spawn(&mut game, P, copier, Zone::Hand);
    let artifact = put(&mut game, P, "Gingerbrute", Zone::Graveyard);
    spawn(&mut game, P.other(), cage, Zone::Battlefield);
    cast(&mut game, spell, Some(Target::Card(artifact)));
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    let cohort = copies(&game, card("Gingerbrute"));
    let [created] = cohort.as_slice() else {
        panic!("copy of the legal target");
    };
    assert_eq!(stats(&game, created.id), (4, 4));
    assert!(created.has_subtype("Zombie"));
    assert!(!created.has_subtype("Golem"));
    assert!(created.has_subtype("Food"));
    assert_ne!(created.kinds & 16, 0);
    assert_eq!(game.object_mana_value(created.id), 1);
}

#[test]
fn gift_offers_a_public_owned_graveyard_cost_and_only_entrants_gain_noncopiable_haste() {
    let gift = card("Arcane Signet");
    let cage = card("Grafdigger's Cage");
    let _rules = fixture_rules::activate(&[(gift, &GIFT), (cage, &NO_GRAVEYARD_EXILE)]);
    let mut game = scenario(P);
    spawn(&mut game, P, gift, Zone::Battlefield);
    let bear = put(&mut game, P, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut game, P.other(), "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut game, P, "Island", Zone::Graveyard);
    let choose = |game: &Game, id| Action::SelectResolutionExile {
        object: game.object_ref(id),
    };
    let begin = |game: &mut Game| {
        game.begin_step(Step::BeginCombat);
        game.give_priority();
        game.prepare_triggers();
        pass_pair(game);
    };

    let mut locked = game.clone();
    spawn(&mut locked, P.other(), cage, Zone::Battlefield);
    begin(&mut locked);
    settle(&mut locked);
    assert_eq!(locked.object_view(bear).zone, Zone::Graveyard);
    assert!(copies(&locked, card("Grizzly Bears")).is_empty());

    begin(&mut game);
    for id in [foreign, land] {
        let illegal = choose(&game, id);
        reject(&mut game, illegal);
    }
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    assert_eq!(declined.object_view(bear).zone, Zone::Graveyard);
    assert!(copies(&declined, card("Grizzly Bears")).is_empty());

    let accepted = choose(&game, bear);
    act(&mut game, accepted);
    settle(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Exile);
    let cohort = copies(&game, card("Grizzly Bears"));
    let [created] = cohort.as_slice() else {
        panic!("copy of the paid card");
    };
    assert_eq!(stats(&game, created.id), (4, 4));
    assert!(created.keywords.contains(Keywords::HASTE));
    assert!(
        !game
            .copiable_recipe(created.reference)
            .intrinsic_keywords()
            .contains(Keywords::HASTE)
    );
    assert!(created.has_subtype("Zombie"));
}

#[test]
fn eternalize_pays_one_private_hand_card_and_keeps_both_costs_paid_if_countered() {
    const PAID_COPY: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Discard,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                }),
                ..GRAVEYARD_ACTIVATION.cost
            },
            ..GRAVEYARD_ACTIVATION
        }],
        ..CAT
    };
    let cat = card("Savannah Lions");
    let _rules = fixture_rules::activate(&[(cat, &PAID_COPY)]);
    let mut game = scenario(P);
    let source = spawn(&mut game, P, cat, Zone::Graveyard);
    let mut empty_hand = game.clone();
    reject(&mut empty_hand, activation(source));

    let hand = put(&mut game, P, "Forest", Zone::Hand);
    let spare = put(&mut game, P, "Island", Zone::Hand);
    let counter = put(&mut game, P.other(), "Tale's End", Zone::Hand);
    let exact = game.object_ref(hand);
    act(&mut game, activation(source));
    assert!(
        !game
            .observe(P.other())
            .objects
            .iter()
            .any(|view| view.reference == exact)
    );
    let mut matched = false;
    for _ in 0..8 {
        if game.state.announcing.is_none() {
            break;
        }
        let options = game.legal_actions();
        if let Some((index, action)) = options.iter().enumerate().find(|(_, action)| {
            matches!(action, Action::ChooseAdditionalCost { object } if *object == exact)
                || matches!(action, Action::Discard { card } if *card == hand)
        }) {
            let mut indexed = game.clone();
            indexed.apply_index(P, game.revision(), index).unwrap();
            act(&mut game, action.clone());
            assert_eq!(indexed.snapshot(), game.snapshot());
            matched = true;
        } else {
            choose(&mut game, |action| {
                matches!(
                    action,
                    Action::ChooseActivationCost { .. }
                        | Action::BeginOrderedCosts
                        | Action::FinishAdditionalCostGroup
                        | Action::PayCosts { .. }
                )
            });
        }
    }
    assert!(matched);
    assert!(game.state.announcing.is_none());
    assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
    assert_eq!(game.object_view(spare).zone, Zone::Hand);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    let copy_activation = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Stack(copy_activation)));
    settle(&mut game);
    assert_eq!(game.object_view(hand).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    assert!(copies(&game, cat).is_empty());
}
