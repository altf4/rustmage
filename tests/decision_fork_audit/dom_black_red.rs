//! Public and private exact-zone choices introduced in Dominaria.
use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    life_loss_mixed_exile(audit);
    choose_opposing_permanents_for_counters(audit);
}

fn life_loss_mixed_exile(audit: &mut Audit) {
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::LifeLost {
                relation: CastRelation::You,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileOwnCardsOrControlledPermanentsRepeated(
                AmountValue::LifeEventAmount,
            )],
        }],
        ..CardRules::EMPTY
    };
    const LOSS: CardRules = spell(&[Instruction::LoseLife(PlayerSet::Controller, 3)]);
    let mut t = Deal::new(&["Hill Giant", "Opt", "Shock", "Murder"])
        .rules("Hill Giant", &OBSERVER)
        .rules("Opt", &LOSS)
        .start(audit);
    t.resolve("Hill Giant");
    t.resolve("Opt");
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    let hand = t.game().object_ref(t.id("Murder"));
    let hidden = t.game().object_ref(t.id("Shock"));
    let graveyard = t.game().object_ref(t.id("Opt"));
    let permanent = t.game().object_ref(t.id("Hill Giant"));
    let own = t.game().observe(P0).effect_choice.unwrap();
    let other = t.game().observe(P1).effect_choice.unwrap();
    assert_eq!(own.required, [3, 0]);
    assert!(!own.optional);
    assert!(own.candidates.contains(&hand));
    assert!(!other.candidates.contains(&hand));
    assert!(!other.candidates.contains(&hidden));
    assert!(other.candidates.contains(&graveyard));
    assert!(other.candidates.contains(&permanent));
    for object in [hand, graveyard, permanent] {
        assert_eq!(t.kind(), K::EffectChoice);
        t.act(Action::ChooseEffectObject { object });
        assert_eq!(t.game().object_view(object.card).zone, Zone::Exile);
    }
    assert_eq!(t.kind(), K::Priority);
    assert!(!t.game().observe(P1).known_hand.contains(&hidden));
}

pub(super) fn exercise_search(audit: &mut Audit) {
    const SPLIT: CardRules = spell(&[Instruction::search_required(SearchSpec {
        filter: SearchFilter::Any,
        maximum: 2,
        destination: SearchDestination::ControllerChosenHandRestGraveyard,
        tapped: false,
        reveal: false,
    })]);
    let mut t = Deal::new(&["Opt"])
        .top(&["Bear Cub", "Hill Giant", "Murder"])
        .rules("Opt", &SPLIT)
        .start(audit);
    t.resolve("Opt");
    let find = |game: &Game, name| {
        game.legal_actions()
            .into_iter()
            .find_map(|action| match action {
                Action::ChooseSearch { card } if game.object_view(card).card == named(name) => {
                    Some(card)
                }
                _ => None,
            })
            .unwrap()
    };
    let a = find(t.game(), "Bear Cub");
    t.act(Action::ChooseSearch { card: a });
    let b = find(t.game(), "Hill Giant");
    t.act(Action::ChooseSearch { card: b });
    t.act(Action::FinishSearch);
    assert_eq!(t.kind(), K::EffectSearch);
    assert_eq!(t.game().actor(), Some(P0));
    let own = t.game().observe(P0);
    let other = t.game().observe(P1);
    assert_eq!(own.search_distribution.unwrap().candidates.len(), 2);
    assert!(other.search_distribution.is_none());
    assert!(other.zone_reveals.is_empty());
    let object = t.game().object_ref(a);
    t.act(Action::ChooseSearchHand { object });
    assert_eq!(t.game().object_view(a).zone, Zone::Hand);
    assert_eq!(t.game().object_view(b).zone, Zone::Graveyard);
    assert!(
        !t.game()
            .observe(P1)
            .known_hand
            .contains(&t.game().object_ref(a))
    );
}

fn choose_opposing_permanents_for_counters(audit: &mut Audit) {
    const BODY: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        extras: &CardExtras {
            opening_hand_battlefield: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const SELECT: CardRules = spell(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::RememberOpposingPermanentsWithoutKinds(32),
            players: PlayerSet::Controller,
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
            amount: 4,
            optional_skip: None,
        },
        Instruction::PutRememberedPermanentCounters {
            kind: CounterKind::Aim,
            amount: 1,
        },
    ]);
    let mut t = Deal::new(&["Opt", "Grizzly Bears"])
        .other(&["Bear Cub", "Hill Giant", "Leyline of Hope"])
        .rules("Opt", &SELECT)
        .rules("Grizzly Bears", &BODY)
        .rules("Bear Cub", &BODY)
        .rules("Hill Giant", &BODY)
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    let first = t.game().object_ref(t.id("Bear Cub"));
    let second = t.game().object_ref(t.id("Hill Giant"));
    for viewer in [P0, P1] {
        let choice = t.game().observe(viewer).effect_choice.unwrap();
        assert_eq!(choice.required, [2, 0]);
        assert!(!choice.optional);
        assert_eq!(choice.candidates, vec![first, second]);
    }
    t.act(Action::ChooseEffectObject { object: second });
    t.act(Action::ChooseEffectObject { object: first });
    assert_eq!(t.kind(), K::Priority);
    for card in [first.card, second.card] {
        assert_eq!(t.game().counter_count(card, CounterKind::Aim), 1);
    }
}

pub(super) fn exercise_replacements(audit: &mut Audit) {
    choose_color_damage_increase(audit);
    const CREATE: CardRules = spell(&[Instruction::CreateSizedTokenThenDamageController {
        token: Card::DrakeToken,
        size: AmountValue::Fixed(3),
    }]);
    let mut t = Deal::new(&["Doubling Season", "Divine Visitation", "Opt"])
        .rules("Opt", &CREATE)
        .start(audit);
    t.resolve("Doubling Season");
    t.resolve("Divine Visitation");
    t.resolve("Opt");
    assert_eq!(t.kind(), K::Replacement);
    t.first(K::Replacement);
    assert_eq!(t.kind(), K::Priority);
    let tokens: Vec<_> = t.game().controlled_token_ids(P0).collect();
    assert_eq!(tokens.len(), 2);
    assert_eq!(t.game().state.players[P0.index()].life, 14);
    for token in tokens {
        assert_eq!(t.game().object_view(token).power, 4);
        assert!(t.game().state.objects[token as usize].dealt_damage_this_turn);
    }
}

pub(super) fn exercise_cast(audit: &mut Audit) {
    const EMBLEM: Card = Card::from_catalogue_id(10916);
    const RULES: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::EmblemCastOwnGraveyardInstantSorcery],
        }],
        ..CardRules::EMPTY
    };
    const MAKE: CardRules = spell(&[Instruction::CreateEmblems {
        players: PlayerSet::Controller,
        factory: EMBLEM,
    }]);
    let mut t = Deal::new(&["Opt", "Think Twice"])
        .rules("Opt", &MAKE)
        .rules("@emblem/m20-chandra-awakened-inferno", &RULES)
        .start(audit);
    t.resolve("Opt");
    t.resolve("Think Twice");
    let card = t.id("Think Twice");
    let permission = t.game().observe(P0).paid_graveyard_cast_permissions[0];
    assert!(permission.emblem_own_graveyard_instant_sorcery);
    t.act(Action::AnnounceGraveyardPaid {
        object: t.game().object_ref(card),
        permission: permission.id,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    });
    t.finish_payment();
    t.pass();
    assert_eq!(t.game().object_view(card).zone, Zone::Exile);
}

fn choose_color_damage_increase(audit: &mut Audit) {
    const INCREASE: CardRules = spell(&[Instruction::IncreaseControlledColorDamageThisTurn {
        color: ChoiceColor::Red,
        amount: 2,
    }]);
    let mut t = Deal::new(&["Opt", "Shock", "Solphim, Mayhem Dominus"])
        .rules("Opt", &INCREASE)
        .start(audit);
    t.resolve("Solphim, Mayhem Dominus");
    t.resolve("Opt");
    t.cast("Shock", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::Replacement);
    assert_eq!(t.game().actor(), Some(P1));
    let view = t.game().observe(P1).replacement_choice.unwrap();
    let effect = view.color_damage_increases[0].id;
    t.act(Action::ChooseResolvedDamageReplacement { effect });
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().state.players[P1.index()].life, 12);
}

pub(super) fn exercise_nested_sacrifice_mana(audit: &mut Audit) {
    const RED: Mana = [0, 0, 0, 1, 0, 0];
    const PROVIDER: CardRules = CardRules {
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: Some("Goblin"),
                    },
                }),
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed(RED))])
        }],
        ..opener(1, 1)
    };
    const FODDER: CardRules = opener(1, 1);
    let mut t = Deal::new(&["Goblin Motivator", "Goblin Instigator", "Mountain", "Shock"])
        .rules("Goblin Motivator", &PROVIDER)
        .rules("Goblin Instigator", &FODDER)
        .begin(audit);
    t.open();
    let mountain = t.id("Mountain");
    t.land("Mountain");
    t.announce("Shock");
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    let source = t.id("Goblin Motivator");
    let fodder = t.id("Goblin Instigator");
    for selected in [fodder, source] {
        assert_eq!(t.kind(), K::PayCosts);
        let object = t.game().object_ref(selected);
        if selected == source {
            let source = t.game().object_ref(source);
            t.act_raw(Action::AnnounceManaWithSacrifice {
                source,
                ability: 0,
                sacrifice: object,
            });
        } else {
            t.act(Action::AnnounceMana {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
                production: RED,
            });
            assert_eq!(t.kind(), K::AdditionalCost);
            t.act(Action::ChooseAdditionalCost { object });
        }
        assert_eq!(t.kind(), K::PayCosts);
        t.act(Action::PayCosts { payment: [0; 6] });
        assert_eq!(t.game().object_view(selected).zone, Zone::Graveyard);
        assert!(!t.game().object_view(mountain).tapped);
        assert_eq!(t.kind(), K::PayCosts);
        assert!(t.game().state.stack.is_empty());
    }
    t.act(Action::PayCosts { payment: RED });
    assert_eq!(t.game().state.stack.len(), 1);
    t.pass();
    assert_eq!(t.game().observe(P1).players[1].life, 18);
}
