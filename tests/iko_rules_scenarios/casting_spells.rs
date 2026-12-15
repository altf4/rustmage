use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const BAN: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentNonhandCastProhibited],
    }],
    ..CardRules::EMPTY
};

const RECOVER: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayFromGraveyardOnceEachOwnTurn {
            spells: CastFilter::Permanent,
            maximum_mana_value: Some(2),
            lands: false,
            granted_trigger: None,
        }],
    }],
    ..CardRules::EMPTY
};

fn graveyard_spell(card: CardId, source: ObjectRef) -> Action {
    Action::AnnounceSourceGraveyard {
        card,
        source,
        play_kind: SourcePlayKind::FilteredGraveyardPlay,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn opposing_nonhand_prohibition_tracks_control_and_still_permits_lands_and_actions() {
    let _scope = fixture_rules::activate(&[(Card::GoblinPiker, &BAN), (Card::HillGiant, &RECOVER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let permission = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Graveyard);
    let played = spawn(&mut game, p, Card::GrizzlyBears, Zone::Exile);
    game.grant_exile_play_permission(p, game.object_ref(played), false);
    let land = spawn(&mut game, p, Card::Forest, Zone::Exile);
    game.grant_exile_play_permission(p, game.object_ref(land), false);
    let top = spawn(&mut game, p, Card::GrizzlyBears, Zone::Library);
    game.state.players[p.index()].library_top_play = true;
    let hand = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let provider = spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let actions = [
        graveyard_spell(bear, game.object_ref(permission)),
        Action::AnnounceExile { card: played },
        Action::AnnounceCast { card: top },
    ];
    for action in &actions {
        reject(&mut game, action.clone());
    }
    let mut stolen = game.clone();
    stolen.record_control(stolen.object_ref(provider), p, None);
    for action in &actions {
        assert!(stolen.legal_actions().contains(action), "{action:?}");
    }
    act(&mut game, Action::PlayLand { card: land });
    act(&mut game, Action::TapMana { card: land });
    cast(&mut game, hand, None);
    settle(&mut game);
    assert!(game.on_battlefield(hand));
    game.move_object(provider, Zone::Graveyard);
    for action in &actions {
        assert!(game.legal_actions().contains(action), "{action:?}");
    }
}

#[test]
fn graveyard_permission_is_per_source_with_x_cap_and_no_land_play() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &RECOVER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let provider = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let second = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let source = game.object_ref(provider);
    let hydra = put(&mut game, p, "Wildwood Scourge", Zone::Graveyard);
    let land = spawn(&mut game, p, Card::Forest, Zone::Graveyard);
    let bear = spawn(&mut game, p, Card::GrizzlyBears, Zone::Graveyard);
    let instant = spawn(&mut game, p, Card::Shock, Zone::Graveyard);
    reject(
        &mut game,
        Action::PlaySourceGraveyardLand {
            card: land,
            source,
            play_kind: SourcePlayKind::FilteredGraveyardPlay,
        },
    );
    reject(&mut game, graveyard_spell(instant, source));
    act(&mut game, graveyard_spell(hydra, source));
    reject(&mut game, Action::ChooseX { value: 2 });
    act(&mut game, Action::ChooseX { value: 1 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 1);
    reject(&mut game, graveyard_spell(bear, source));
    assert!(
        game.legal_actions()
            .contains(&graveyard_spell(bear, game.object_ref(second)))
    );
    game.move_object(provider, Zone::Exile);
    game.move_object(provider, Zone::Battlefield);
    reject(&mut game, graveyard_spell(bear, source));
    assert!(
        game.legal_actions()
            .contains(&graveyard_spell(bear, game.object_ref(provider)))
    );
}

const COMPOSITION: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        cost_reductions: &[SpellReduction {
            source_only: true,
            filter: CastFilter::Any,
            amount: SpellReductionAmount::Fixed(2),
            turn: CostTurn::Any,
            guard: StepGuard::ControlsCreaturesWithAndWithoutSubtype("Human"),
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn subtype_discount_needs_both_classes_of_controlled_creatures() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &COMPOSITION)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
        let actor = Action::AnnounceCast { card: spell };
        let foreign = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
        put(&mut game, p, "Barkform Harvester", Zone::Battlefield);
        reject(&mut game, actor.clone());
        put(&mut game, p, "Charming Prince", Zone::Battlefield);
        reject(&mut game, actor.clone());
        game.record_control(game.object_ref(foreign), p, None);
        act(&mut game, actor);
        pay(&mut game);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

const CHOSEN: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::SourceChosenCardType,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const TYPE_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(0, CHOSEN)],
}];
const TYPE_PROVIDER: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: TYPE_GROUPS,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::AnyCardType),
        cost_reductions: &[CHOSEN],
        static_ability_groups: TYPE_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn unrestricted_entry_type_is_public_and_multiple_types_do_not_double_one_discount() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &TYPE_PROVIDER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::HillGiant, Zone::Hand);
    let target = put(&mut game, p, "Barkform Harvester", Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let choice = |kind| Action::ChooseEntryValue {
        value: EntryChoiceValue::AnyCardType(kind),
    };
    assert!(
        game.legal_actions()
            .contains(&choice(CardTypeChoice::Noncreature(
                NoncreatureCardType::Land
            )))
    );
    let mut artifact = game.clone();
    act(
        &mut artifact,
        choice(CardTypeChoice::Noncreature(NoncreatureCardType::Artifact)),
    );
    act(&mut game, choice(CardTypeChoice::Creature));
    assert_eq!(
        game.observe(p.other())
            .objects
            .iter()
            .find(|o| o.id == source)
            .unwrap()
            .entry_choice,
        Some(EntryChoiceValue::AnyCardType(CardTypeChoice::Creature))
    );
    for game in [&mut artifact, &mut game] {
        game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(game, Action::AnnounceCast { card: target });
        game.state.players[p.index()].mana[5] = 2;
        cast(game, target, None);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

const FLASH_REDUCTION: SpellReduction = SpellReduction {
    filter: CastFilter::HasAnyKeyword(Keywords::FLASH),
    ..CHOSEN
};
const FLASH_GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::CostReduction(0, FLASH_REDUCTION),
        StaticAbilityFragment::ControlledKeywordSpellsUncounterable(Keywords::FLASH),
    ],
}];
const FLASH_REWARD: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: FLASH_GROUPS,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::HasAnyKeyword(Keywords::FLASH),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    extras: &CardExtras {
        cost_reductions: &[FLASH_REDUCTION],
        static_ability_groups: FLASH_GROUPS,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CONDITIONAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::FlashWhileControlKeyword(Keywords::FLASH)),
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1,
                source_only: false,
                nonland: false,
                other: false,
                keywords: Keywords::NONE,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn conditional_flash_locks_price_before_sacrifice_but_cast_and_counter_events_check_live_abilities()
{
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &FLASH_REWARD),
        (Card::Divination, &CONDITIONAL),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.active = p.other();
    let provider = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let spare = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    let announce = Action::AnnounceCast { card: spell };
    reject(&mut game, announce.clone());
    let flash = put(&mut game, p, "Spectral Sailor", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut game, announce);
    for sacrifice in [spare, flash] {
        let mut paid = game.clone();
        act(
            &mut paid,
            Action::ChooseAdditionalCost {
                object: game.object_ref(sacrifice),
            },
        );
        pay(&mut paid);
        let live = sacrifice == spare;
        assert_eq!(paid.state.players[p.index()].mana, [0; 6]);
        assert_eq!(paid.object_view(sacrifice).zone, Zone::Graveyard);
        assert_eq!(paid.state.stack.len(), 1 + usize::from(live));
        assert_eq!(paid.keywords(spell).contains(Keywords::FLASH), live);
        assert_eq!(paid.stack_item_is_counterable(&paid.state.stack[0]), !live);
        if live {
            let mut removed = paid.clone();
            removed.move_object(provider, Zone::Graveyard);
            assert!(removed.stack_item_is_counterable(&removed.state.stack[0]));
        }
        let counter = spawn(&mut paid, p.other(), Card::Counterspell, Zone::Hand);
        if paid.actor() == Some(p) {
            act(&mut paid, Action::Pass);
        }
        cast(&mut paid, counter, Some(Target::Spell(spell)));
        settle(&mut paid);
        assert_eq!(
            paid.state.players[p.index()].cards_drawn_this_turn,
            u64::from(live)
        );
    }
}

#[test]
fn a_timing_permission_is_not_flash_for_price_rewards_or_countering() {
    const TIMING: CardRules = CardRules {
        effect: Effect::Spell(TargetPlan::NONE, &[]),
        extras: &CardExtras {
            self_cast_timing: Some(SelfCastTiming::ControlSubtype("Goblin")),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[
        (Card::GoblinPiker, &FLASH_REWARD),
        (Card::Divination, &TIMING),
    ]);
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.active = p.other();
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card: spell });
    game.state.players[p.index()].mana[5] = 2;
    cast(&mut game, spell, None);
    assert_eq!(game.state.stack.len(), 1);
    assert!(game.stack_item_is_counterable(&game.state.stack[0]));
}

const TAX: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::OpposingSpellTaxPerControlledKeywordCreature {
                keyword: Keywords::FLYING,
                generic: 2,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const TWO: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Creature),
            TargetSpec::one(TargetRule::Creature),
        ]),
        &[
            Instruction::Tap,
            Instruction::SelectGroup(1),
            Instruction::Tap,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn flying_target_tax_counts_distinct_recipients_per_provider_across_groups() {
    let _scope = fixture_rules::activate(&[(Card::GoblinPiker, &TAX), (Card::Shock, &TWO)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let provider = spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let ally = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let own = spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    game.grant_keyword_effects(&[ally], game.object_ref(provider), Keywords::FLYING);
    let pick = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    for (first, second, expected) in [
        (provider, provider, 2),
        (provider, ally, 4),
        (ally, own, 2),
        (own, own, 0),
    ] {
        let mut branch = game.clone();
        branch.state.players[p.index()].mana = [0, 0, 0, 1, 0, expected];
        act(&mut branch, Action::AnnounceCast { card: spell });
        act(&mut branch, pick(first));
        act(&mut branch, pick(second));
        pay(&mut branch);
        assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
    }
    spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 4];
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, pick(ally));
    reject(&mut game, pick(provider));
    act(&mut game, pick(own));
    pay(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn nonhand_prohibition_filters_a_resolution_offer_per_card_without_revealing_the_hand() {
    const OFFER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CastOwnedHandGraveyardExileFree(
                CastFilter::Creature,
            )],
        ),
        ..CardRules::EMPTY
    };
    let _scope = fixture_rules::activate(&[(Card::GoblinPiker, &BAN), (Card::Divination, &OFFER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let ban = spawn(&mut game, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let hand = spawn(&mut game, p, Card::GrizzlyBears, Zone::Hand);
    let exposed =
        [Zone::Exile, Zone::Graveyard].map(|zone| spawn(&mut game, p, Card::GrizzlyBears, zone));
    let offer = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, offer, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.observe(p.other()).resolution_free_casts.is_none());
    assert!(game.observe(p.other()).objects.iter().all(|o| o.id != hand));
    let mut removed = game.clone();
    removed.move_object(ban, Zone::Graveyard);
    for id in exposed {
        let choice = Action::CastExiledDuringResolution {
            object: game.object_ref(id),
            face: CastFace::Normal,
        };
        reject(&mut game, choice.clone());
        assert!(removed.legal_actions().contains(&choice));
    }
    let object = game.object_ref(hand);
    act(
        &mut game,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().origin,
        Zone::Hand
    );
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert!(game.on_battlefield(hand));
}

#[test]
fn a_menace_discount_needs_the_casters_creature_to_have_menace() {
    const DISCOUNT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[
                Instruction::GainControlUntilEndTurn,
                Instruction::Untap,
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
            ],
        ),
        extras: &CardExtras {
            cost_reductions: &[SpellReduction {
                source_only: true,
                filter: CastFilter::Any,
                amount: SpellReductionAmount::Fixed(3),
                turn: CostTurn::Any,
                guard: StepGuard::Expression {
                    value: StatValue::ControlledCreatureKeywordCount(Keywords::MENACE),
                    minimum: Some(1),
                    maximum: None,
                },
            }],
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let definition = Card::from_name("Involuntary Employment").unwrap();
    let _scope = fixture_rules::activate(&[(definition, &DISCOUNT)]);
    let p = Player::P1;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    let enemy = spawn(&mut game, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    let land = spawn(&mut game, p, Card::Forest, Zone::Battlefield);
    let own = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let spell = spawn(&mut game, p, definition, Zone::Hand);
    game.state.objects[enemy as usize].tapped = true;
    game.grant_keyword_effects(&[enemy, land], game.object_ref(land), Keywords::MENACE);
    let start = Action::AnnounceCast { card: spell };
    reject(&mut game, start.clone());
    game.grant_keyword_effects(&[own], game.object_ref(land), Keywords::MENACE);
    let mut stripped = game.clone();
    stripped.remove_abilities_exact(
        &[game.object_ref(own)],
        game.object_ref(land),
        p,
        AnimationDuration::EndOfTurn,
    );
    reject(&mut stripped, start.clone());
    act(&mut game, start);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    assert_eq!(game.mana_payment_domain().unwrap().generic, 0);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).controller, p);
    assert!(!game.object_view(enemy).tapped && game.keywords(enemy).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert_eq!(game.object_view(enemy).controller, p.other());
    assert!(!game.keywords(enemy).contains(Keywords::HASTE));
}
