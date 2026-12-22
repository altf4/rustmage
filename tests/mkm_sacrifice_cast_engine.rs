//! A simultaneous sacrifice batch funds an exact immediate free-cast offer.

use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OTHER_CREATURE: SacrificeFilter = SacrificeFilter {
    keywords: Keywords::NONE,
    source_only: false,
    kinds: 1,
    nonland: false,
    other: true,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};

const ATTACK: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MaySacrificeAnyNumberForPower(OTHER_CREATURE),
            Instruction::ExileTopCastFree {
                amount: AmountValue::SacrificedPower,
                kinds: 4 | 8,
            },
        ],
    }],
    ..CardRules::EMPTY
};

fn attack(game: &mut Game, source: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: source });
    act(game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
}

fn resolve_attack(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn sacrifice(game: &Game, card: CardId) -> Action {
    Action::Sacrifice {
        object: game.object_ref(card),
    }
}

fn offer(game: &Game, card: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: game.object_ref(card),
        face,
    }
}

fn finish_cast(game: &mut Game, target: Option<Target>, sacrifice: Option<ObjectRef>) {
    for _ in 0..12 {
        match game.state.pending {
            Pending::ResolutionCasts { .. } => return,
            Pending::CastCosts { .. } => choose(game, |action| {
                matches!(action, Action::ChooseCastCost { .. })
            }),
            Pending::AdditionalCost { .. } => act(
                game,
                Action::ChooseAdditionalCost {
                    object: sacrifice.expect("mandatory creature"),
                },
            ),
            Pending::PayCosts { .. } => pay(game),
            Pending::Targets { .. } => act(
                game,
                Action::ChooseTarget {
                    target: target.expect("spell target"),
                },
            ),
            ref other => panic!("unexpected free-cast continuation {other:?}"),
        }
    }
    panic!("free cast did not commit");
}

struct ClearPrevention;

impl Drop for ClearPrevention {
    fn drop(&mut self) {
        zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|slot| slot.set(None));
    }
}

#[test]
fn signed_last_known_power_exiles_the_exact_top_cohort_and_offers_only_spell_faces() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Bear Cub").unwrap(), &ATTACK)]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        game.state.players[player.index()].mana = [0; 6];
        let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let lord = put(&mut game, player, "Imperious Perfect", Zone::Battlefield);
        let buffed = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        let negative = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
        game.state.objects[negative as usize].growth.power = -3;
        let boosted = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[boosted as usize].growth.power = 1;
        let prevented = put(&mut game, player, "Earthshaker Dreadmaw", Zone::Battlefield);
        let reserve = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let foreign = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        put(&mut game, opponent, "Rest in Peace", Zone::Battlefield);
        let unrelated = put(&mut game, player, "Shock", Zone::Exile);
        let [
            outside,
            land,
            adventure,
            target_spell,
            x_spell,
            mandatory,
            creature,
        ] = [
            "Divination",
            "Forest",
            "Frolicking Familiar",
            "Shock",
            "Exsanguinate",
            "Corrupted Conviction",
            "Grizzly Bears",
        ]
        .map(|name| put(&mut game, player, name, Zone::Library));

        assert_eq!(stats(&game, buffed).0, 2);
        assert_eq!(stats(&game, negative).0, -1);
        attack(&mut game, attacker);
        resolve_attack(&mut game);
        for card in [attacker, foreign] {
            let illegal = sacrifice(&game, card);
            reject(&mut game, illegal);
        }

        let mut zero = game.clone();
        act(&mut zero, Action::FinishEffectChoice);
        assert_eq!(zero.object_view(creature).zone, Zone::Library);
        assert!(zero.observe(player).resolution_free_casts.is_none());

        let mut below_zero = game.clone();
        let choose_negative = sacrifice(&below_zero, negative);
        act(&mut below_zero, choose_negative);
        act(&mut below_zero, Action::FinishEffectChoice);
        assert_eq!(below_zero.object_view(negative).zone, Zone::Exile);
        assert_eq!(below_zero.object_view(creature).zone, Zone::Library);
        assert!(below_zero.observe(player).resolution_free_casts.is_none());

        for card in [lord, buffed, negative, boosted, prevented] {
            let action = sacrifice(&game, card);
            act(&mut game, action.clone());
            reject(&mut game, action);
            assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        }
        {
            let _clear = ClearPrevention;
            zone_replacements::TEST_PREVENT_ZONE_MOVE
                .with(|slot| slot.set(Some(game.object_ref(prevented))));
            act(&mut game, Action::FinishEffectChoice);
            assert_eq!(game.state.pending, Pending::ZoneReplacement { player });
            act(
                &mut game,
                Action::ChooseZoneReplacement {
                    effect: ZoneReplacementKind::Prevent,
                },
            );
        }
        for card in [
            lord,
            buffed,
            negative,
            boosted,
            land,
            adventure,
            target_spell,
            x_spell,
            mandatory,
            creature,
        ] {
            assert_eq!(game.object_view(card).zone, Zone::Exile);
        }
        assert_eq!(game.object_view(prevented).zone, Zone::Battlefield);
        assert_eq!(game.object_view(outside).zone, Zone::Library);
        assert!(game.state.stack.is_empty());
        let cohort = game.observe(opponent).resolution_free_casts.unwrap();
        assert_eq!(cohort.remaining.len(), 6);
        assert_eq!(cohort.spell_kinds, 4 | 8);
        for card in [creature, land, outside, unrelated, adventure] {
            let illegal = offer(&game, card, CastFace::Normal);
            reject(&mut game, illegal);
        }
        assert!(
            game.legal_actions()
                .contains(&offer(&game, adventure, CastFace::Adventure))
        );
        reject(&mut game, Action::PlayLand { card: land });

        let mut stale = game.clone();
        stale.move_object(target_spell, Zone::Hand);
        stale.move_object(target_spell, Zone::Exile);
        let stale_offer = offer(&stale, target_spell, CastFace::Normal);
        reject(&mut stale, stale_offer);

        let mut declined = game.clone();
        act(&mut declined, Action::FinishResolutionCasts);
        assert_eq!(declined.object_view(target_spell).zone, Zone::Exile);
        let declined_offer = offer(&declined, target_spell, CastFace::Normal);
        reject(&mut declined, declined_offer);

        let cast_x = offer(&game, x_spell, CastFace::Normal);
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == cast_x)
            .unwrap();
        let saved = game.snapshot();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, cast_x.clone());
        assert_eq!(game.snapshot(), indexed.snapshot());
        indexed.restore(&saved).unwrap();
        act(&mut indexed, cast_x);
        assert_eq!(game.snapshot(), indexed.snapshot());
        reject(&mut game, Action::ChooseX { value: 1 });
        finish_cast(&mut game, None, None);
        assert_eq!(game.state.stack.last().unwrap().x, Some(0));

        let cast_target = offer(&game, target_spell, CastFace::Normal);
        act(&mut game, cast_target);
        finish_cast(&mut game, Some(Target::Player(opponent)), None);

        let cast_mandatory = offer(&game, mandatory, CastFace::Normal);
        act(&mut game, cast_mandatory);
        let exact_reserve = game.object_ref(reserve);
        finish_cast(&mut game, None, Some(exact_reserve));
        assert_eq!(game.object_view(reserve).zone, Zone::Exile);
        assert_eq!(game.state.stack.len(), 3);
        for spell in &game.state.stack {
            let cast = spell.cast.unwrap();
            assert_eq!(cast.method, CastMethod::Free);
            assert_eq!(cast.payment, [0; 6]);
        }

        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 2);
        assert_eq!(game.object_view(adventure).zone, Zone::Exile);
        assert_eq!(game.object_view(land).zone, Zone::Exile);
        assert_eq!(game.object_view(attacker).zone, Zone::Battlefield);
    }
}

#[test]
fn other_creature_exclusion_is_qualified_by_the_attackers_exact_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Bear Cub").unwrap(), &ATTACK)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    attack(&mut game, attacker);
    let prior = game.object_ref(attacker);
    game.move_object(attacker, Zone::Hand);
    game.move_object(attacker, Zone::Battlefield);
    assert_ne!(game.object_ref(attacker), prior);
    resolve_attack(&mut game);
    reject(&mut game, Action::Sacrifice { object: prior });
    let current = sacrifice(&game, attacker);
    act(&mut game, current);
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(game.object_view(attacker).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(player)
            .resolution_free_casts
            .unwrap()
            .remaining
            .len(),
        4
    );
    act(&mut game, Action::FinishResolutionCasts);
}

const OPTIONAL_SACRIFICE_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::Grow {
                subject: Subject::Targets,
                power: -3,
                toughness: -3,
            },
            Instruction::Skip(1),
            Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
            },
            Instruction::IfSacrificedVehicle { skip: 1 },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::ZERO),
        kicker_additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: SacrificeFilter {
                kinds: 1 | 16,
                other: false,
                ..OTHER_CREATURE
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const COPY_KICKED_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YourSpell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn optional_sacrifice_is_chosen_before_payment_and_copied_as_kicked() {
    let instant = Card::from_name("Murder").unwrap();
    let copy = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (instant, &OPTIONAL_SACRIFICE_CAST),
        (copy, &COPY_KICKED_CAST),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, instant, Zone::Hand);
    let copier = spawn(&mut game, player, copy, Zone::Hand);
    let material = put(&mut game, player, "Mobile Homestead", Zone::Battlefield);
    let spare = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let target = put(
        &mut game,
        opponent,
        "Ghalta, Primal Hunger",
        Zone::Battlefield,
    );

    let old_material = game.object_ref(material);
    game.move_object(material, Zone::Graveyard);
    game.move_object(material, Zone::Battlefield);
    let exact = game.object_ref(material);
    assert_ne!(old_material, exact);
    let enchantment = put(&mut game, player, "Rest in Peace", Zone::Battlefield);
    let before_announcement = game.snapshot();

    act(&mut game, Action::AnnounceCast { card: spell });
    let select_target = Action::ChooseTarget {
        target: Target::Card(target),
    };
    reject(&mut game, Action::ChooseAdditionalCost { object: exact });
    assert!(game.on_battlefield(material));
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseKicker { pay: false });
    act(&mut declined, select_target.clone());
    pay(&mut declined);
    let ordinary = declined.state.stack.last().unwrap();
    assert_eq!(ordinary.cast.unwrap().kicker, Some(false));
    let ordinary_payment = ordinary.cast.unwrap().payment;
    assert!(ordinary.paid_additional_cost.is_none());
    settle(&mut declined);
    assert_eq!(stats(&declined, target), (11, 11));
    assert!(declined.on_battlefield(material));

    act(&mut game, Action::ChooseKicker { pay: true });
    reject(&mut game, Action::ChooseAdditionalCost { object: exact });
    act(&mut game, select_target);
    assert!(game.on_battlefield(material));
    Game::take_choice_checks();
    let cost_view = game.observe(player).additional_cost.unwrap();
    assert_eq!(Game::take_choice_checks(), game.state.objects.len());
    Game::limit_next_legality_check(0);
    let partial = game.observe(player);
    assert!(partial.manual_actions && partial.actions.is_empty());
    assert!(partial.additional_cost.unwrap().candidates.is_empty());
    assert_eq!(Game::take_choice_checks(), 0);
    assert_eq!(cost_view.kind, EffectChoiceKind::Sacrifice);
    assert!(cost_view.candidates.contains(&exact));
    assert!(cost_view.candidates.contains(&game.object_ref(spare)));
    for invalid in [
        old_material,
        game.object_ref(foreign),
        game.object_ref(land),
        game.object_ref(enchantment),
    ] {
        reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
    }

    let select_cost = Action::ChooseAdditionalCost { object: exact };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == select_cost)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    Game::take_choice_checks();
    game.apply(player, select_cost.clone()).unwrap();
    assert_eq!(Game::take_choice_checks(), 1);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, select_cost);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(
        game.observe(player).additional_cost.unwrap().selected,
        Some(exact)
    );
    assert!(game.on_battlefield(material));
    let mut restored = game.clone();
    restored.restore(&before_announcement).unwrap();
    assert_eq!(restored.object_view(spell).zone, Zone::Hand);
    assert_eq!(restored.object_ref(material), exact);
    assert!(restored.on_battlefield(material));

    pay(&mut game);
    assert_eq!(game.object_view(material).zone, Zone::Exile);
    assert_eq!(game.object_view(spare).zone, Zone::Battlefield);
    let original = game.state.stack.last().unwrap();
    let paid = *original.paid_additional_cost.as_deref().unwrap();
    assert_eq!(
        (paid.count, paid.selected, paid.sacrificed_vehicle),
        (1, 1, true)
    );
    let cast_receipt = original.cast.unwrap();
    assert_eq!(cast_receipt.kicker, Some(true));
    assert_eq!(cast_receipt.payment, ordinary_payment);

    cast(&mut game, copier, Some(Target::Spell(spell)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copied = game.state.stack.last().unwrap();
    assert!(copied.is_copy);
    assert_eq!(copied.cast.unwrap().kicker, Some(true));
    assert_eq!(copied.cast.unwrap().payment, [0; 6]);
    assert_eq!(copied.paid_additional_cost.as_deref(), Some(&paid));
    settle(&mut game);
    assert_eq!(stats(&game, target), (6, 6));
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.object_view(spare).zone, Zone::Battlefield);
}

#[test]
fn a_treasure_needed_for_mana_cannot_also_pay_the_optional_sacrifice() {
    let instant = Card::from_name("Murder").unwrap();
    let _rules = fixture_rules::activate(&[(instant, &OPTIONAL_SACRIFICE_CAST)]);
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 1];
    let spell = spawn(&mut game, player, instant, Zone::Hand);
    let target = put(
        &mut game,
        player.other(),
        "Ghalta, Primal Hunger",
        Zone::Battlefield,
    );
    let treasure = game.state.objects.len() as CardId;
    game.create_tokens(player, Card::from_catalogue_id(5302), 1, false);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseKicker { pay: true });
    assert!(game.on_battlefield(treasure));

    act(&mut game, Action::ChooseKicker { pay: false });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production: [0, 0, 1, 0, 0, 0], .. } if *card == treasure),
    );
    assert!(!game.on_battlefield(treasure));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, target), (11, 11));
}

#[test]
fn sacrificed_mana_value_is_owned_by_damage_and_life_instructions_after_the_source_leaves() {
    const MANA_VALUE: AmountValue = AmountValue::SacrificeCostManaValueWithBonus(0);
    const ACTOR: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::Sacrifice,
                    filter: OTHER_CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            })),
            program: &[
                Instruction::DamageScaled(MANA_VALUE),
                Instruction::GainLifeScaled(PlayerSet::Controller, MANA_VALUE),
            ],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            exhaust: false,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &ACTOR)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let paid = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    let exact = game.object_ref(paid);
    act(&mut game, Action::ChooseAdditionalCost { object: exact });
    pay(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Graveyard);
    game.move_object(source, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}
