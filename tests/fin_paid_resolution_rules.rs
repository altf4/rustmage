//! Paid casts from exact public objects during another ability's resolution.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::cards::*;
use rustmage_core::engine::*;

const GRAVE_SPELL: TargetRule = TargetRule::Object {
    zone: TargetZone::Graveyard,
    kinds: 4 | 8,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};
const GRAVE_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(GRAVE_SPELL));
const GRAVE_OFFER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: GRAVE_TARGET,
        program: &[
            Instruction::CastTargetedGraveyardPaid {
                spend_any_mana: true,
                exile_on_graveyard: true,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
const TOP_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileTopMayCastPaidFrom(PlayerSet::Opponent),
            Instruction::IfOfferedCastCommitted { skip: 1 },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5302),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    ..CardRules::EMPTY
};
const MANY_HAND_CASTS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CastAnyNumberFromHandFree,
            Instruction::ExileBattlefieldSourceReturn {
                transformed: false,
                under_owner: true,
            },
        ],
    }],
    ..CardRules::EMPTY
};
const RETURNS_CREATURE_AS_COST: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::ReturnTappedCreature,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 1,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const WATCHES_CASTS: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

fn bound_trigger(g: &mut Game, p: Player, target: CardId) {
    let provider = put(g, p, "Grizzly Bears", Zone::Hand);
    cast(g, provider, None);
    for _ in 0..12 {
        if g.state.stack.last().is_some_and(|item| {
            matches!(item.kind, StackKind::TriggeredAbility { .. })
                && item
                    .targets
                    .iter()
                    .any(|t| t.target == Target::Card(target))
        }) {
            return;
        }
        choose(g, |action| {
            matches!(
                action,
                Action::Pass | Action::PutTrigger { .. } | Action::FinishTargets
            ) || *action
                == Action::ChooseTarget {
                    target: Target::Card(target),
                }
        });
    }
    panic!("12-action graveyard target boundary");
}

fn paid_offer(g: &mut Game) {
    for _ in 0..8 {
        if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
            return;
        }
        act(g, Action::Pass);
    }
    panic!("8-action paid resolution boundary");
}

fn cast_action(g: &Game, card: CardId) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(card),
        face: CastFace::Normal,
    }
}

fn pay_with_discard(g: &mut Game, discard: ObjectRef, island: CardId) {
    for _ in 0..8 {
        if g.state.announcing.is_none() {
            return;
        }
        choose(g, |action| {
            matches!(action, Action::PayCosts { .. })
                || *action == Action::ChooseAdditionalCost { object: discard }
                || *action == Action::TapMana { card: island }
        });
    }
    panic!("8-action paid child payment boundary");
}

#[test]
fn paid_offers_index_mana_permissions_and_reductions_once_for_all_exiled_spells() {
    let player = Player::P0;
    let mut g = scenario(player);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    let ids = (0..32)
        .map(|_| put(&mut g, player, "Grizzly Bears", Zone::Exile))
        .collect::<Vec<_>>();
    let other = put(&mut g, player, "Grizzly Bears", Zone::Exile);
    let remaining = ids.iter().map(|&id| g.object_ref(id)).collect();
    g.offer_cards_with_paid_rules(
        player,
        Zone::Exile,
        remaining,
        Some(1),
        ResolutionPaidCast {
            generic_reduction: 1,
            kinds: 1,
            exile_instants_sorceries: false,
            bottom_on_graveyard: false,
            spend_any_mana: true,
        },
    );
    let before = g.snapshot();
    Game::take_relation_reads();
    let actions = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::CastExiledDuringResolution { .. }))
        .collect::<Vec<_>>();
    let reads = Game::take_relation_reads();
    assert_eq!(
        actions,
        ids.iter()
            .map(|&id| cast_action(&g, id))
            .collect::<Vec<_>>()
    );
    assert_eq!(reads, ids.len(), "index the offer once per menu");
    let refused = cast_action(&g, other);
    reject(&mut g, refused);
    let stale = ids[0];
    g.move_object(stale, Zone::Graveyard);
    g.move_object(stale, Zone::Exile);
    let stale = cast_action(&g, stale);
    reject(&mut g, stale);
    g.restore(&before).unwrap();
    assert!(g.legal_actions().contains(&actions[0]));
}

#[test]
fn repeated_free_hand_casts_include_cards_returned_by_a_cost_and_hold_triggers() {
    let _rules = fixture_rules::activate(&[
        (
            Card::from_name("Phyrexian Arena").unwrap(),
            &MANY_HAND_CASTS,
        ),
        (Card::from_name("Impact Tremors").unwrap(), &WATCHES_CASTS),
        (Card::from_name("Opt").unwrap(), &RETURNS_CREATURE_AS_COST),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Phyrexian Arena", Zone::Battlefield);
    put(&mut game, player, "Impact Tremors", Zone::Battlefield);
    let source_ref = game.object_ref(source);
    let donor = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let donor_ref = game.object_ref(donor);
    game.state.objects[donor as usize].tapped = true;
    let first = put(&mut game, player, "Opt", Zone::Hand);
    let counter = put(&mut game, player, "Negate", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    game.begin_step(Step::End);
    game.prepare_triggers();
    paid_offer(&mut game);
    let cast_from_hand = |game: &Game, card: CardId| Action::CastFreeDuringResolution {
        object: game.object_ref(card),
        face: CastFace::Normal,
    };
    for action in [
        cast_from_hand(&game, donor),
        cast_from_hand(&game, land),
        Action::PlayLand { card: land },
    ] {
        reject(&mut game, action);
    }
    assert!(game.observe(player.other()).resolution_free_casts.is_none());

    let mut declined = game.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    assert_ne!(declined.object_ref(source), source_ref);
    assert!(declined.state.stack.is_empty());
    for id in [first, counter, land] {
        assert_eq!(declined.object_view(id).zone, Zone::Hand);
    }

    let first_action = cast_from_hand(&game, first);
    act(&mut game, first_action);
    for _ in 0..8 {
        if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            ) || *action == Action::ChooseAdditionalCost { object: donor_ref }
        });
    }
    assert_eq!(game.object_view(donor).zone, Zone::Hand);
    assert_ne!(game.object_ref(donor), donor_ref);
    assert!(
        game.observe(player)
            .resolution_free_casts
            .unwrap()
            .remaining
            .contains(&game.object_ref(donor))
    );
    assert!(
        !game
            .legal_actions()
            .contains(&Action::CastFreeDuringResolution {
                object: donor_ref,
                face: CastFace::Normal,
            })
    );
    assert_eq!(game.state.stack.last().unwrap().source().unwrap().id, first);
    let second_action = cast_from_hand(&game, donor);
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == second_action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, second_action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    let counter_action = cast_from_hand(&game, counter);
    act(&mut game, counter_action);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(first),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.state.stack.len(), 3);
    for item in &game.state.stack {
        let cast = item.cast.unwrap();
        assert_eq!(cast.method, CastMethod::Free);
        assert_eq!(cast.origin, Zone::Hand);
        assert_eq!(cast.payment, [0; 6]);
    }
    assert_eq!(game.state.pending_triggers.len(), 3);
    assert_eq!(game.object_ref(source), source_ref);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(
        game.legal_actions(),
        [Action::Concede, Action::FinishResolutionCasts]
    );
    act(&mut game, Action::FinishResolutionCasts);
    assert_ne!(game.object_ref(source), source_ref);
    assert_eq!(game.object_view(first).zone, Zone::Stack);
    assert_eq!(game.object_view(donor).zone, Zone::Stack);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(donor).zone, Zone::Battlefield);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
}

#[test]
fn targeted_paid_cast_uses_actual_mana_and_resumes_owned_parent_once() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE_OFFER)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let child = put(&mut g, p.other(), "Seize the Spoils", Zone::Graveyard);
    let bystander = put(&mut g, p, "Seize the Spoils", Zone::Graveyard);
    let discard = put(&mut g, p, "Forest", Zone::Hand);
    let island = put(&mut g, p, "Island", Zone::Battlefield);
    bound_trigger(&mut g, p, child);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    paid_offer(&mut g);

    let action = cast_action(&g, child);
    let forbidden = cast_action(&g, bystander);
    reject(&mut g, forbidden);
    let opponent = g.observe(p.other());
    assert!(
        opponent
            .objects
            .iter()
            .any(|o| o.id == child && o.zone == Zone::Graveyard)
    );
    assert!(!opponent.objects.iter().any(|o| o.id == discard));
    assert!(!opponent.actions.contains(&action));
    let discard_ref = g.object_ref(discard);
    let saved = g.snapshot();
    let revision = g.revision();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut raw = g.clone();
    let mut indexed = g.clone();
    let mut declined = g.clone();
    drop(g);
    act(&mut raw, action.clone());
    indexed.apply_index(p, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    for branch in [&mut raw, &mut indexed] {
        assert!(branch.state.resolving.is_some());
        pay_with_discard(branch, discard_ref, island);
        assert_eq!(branch.object_view(discard).zone, Zone::Graveyard);
        let packet = branch.state.stack.last().unwrap();
        let cast = packet.cast.unwrap();
        assert_eq!(packet.controller, p);
        assert_eq!(branch.object_view(child).owner, p.other());
        assert_eq!(cast.origin, Zone::Graveyard);
        assert_eq!(cast.method, CastMethod::Normal);
        assert_eq!(cast.payment, [0, 1, 0, 0, 0, 2]);
        assert!(cast.spend_any_mana && cast.exile_on_graveyard);
        assert_eq!(branch.state.players[p.index()].life, 20);
        act(branch, Action::FinishResolutionCasts);
        assert_eq!(branch.state.players[p.index()].life, 21);
        settle(branch);
        assert_eq!(branch.object_view(child).zone, Zone::Exile);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(p, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(child).zone, Zone::Graveyard);
    assert_eq!(declined.state.players[p.index()].life, 21);
    reject(&mut declined, Action::AnnounceCast { card: child });
}

#[test]
fn targeted_permission_rejects_unfundable_cast_and_old_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE_OFFER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let child = put(&mut g, p, "Seize the Spoils", Zone::Graveyard);
    bound_trigger(&mut g, p, child);
    let action = cast_action(&g, child);
    let mut stale = g.clone();
    stale.move_object(child, Zone::Exile);
    stale.move_object(child, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, 20);
    assert_eq!(stale.object_view(child).zone, Zone::Graveyard);

    paid_offer(&mut g);
    reject(&mut g, action);
    assert_eq!(
        g.legal_actions(),
        [Action::Concede, Action::FinishResolutionCasts]
    );
    act(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.object_view(child).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life, 21);
}

#[test]
fn exact_replacement_distinguishes_countering_bounce_and_own_flashback() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &GRAVE_OFFER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Think Twice", Zone::Graveyard);
    let negate = put(&mut g, p.other(), "Negate", Zone::Hand);
    let bounce = put(&mut g, p.other(), "Bilbo's Gambit", Zone::Hand);
    bound_trigger(&mut g, p, spell);
    paid_offer(&mut g);

    let mut flashback = g.clone();
    act(&mut flashback, Action::AnnounceFlashback { card: spell });
    pay(&mut flashback);
    assert_eq!(
        flashback.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Flashback
    );
    act(&mut flashback, Action::FinishResolutionCasts);
    settle(&mut flashback);
    assert_eq!(flashback.object_view(spell).zone, Zone::Exile);

    let normal = cast_action(&g, spell);
    act(&mut g, normal);
    pay(&mut g);
    act(&mut g, Action::FinishResolutionCasts);
    act(&mut g, Action::Pass);
    let mut countered = g.clone();
    cast(&mut countered, negate, Some(Target::Spell(spell)));
    settle(&mut countered);
    assert_eq!(countered.object_view(spell).zone, Zone::Exile);

    act(&mut g, Action::AnnounceCast { card: bounce });
    choose(&mut g, |action| {
        matches!(action, Action::ChooseGift { beneficiary: None })
    });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Hand);
    assert_eq!(g.object_view(spell).owner, p);
}

fn treasure_count(g: &Game, p: Player) -> usize {
    g.observe(p)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == p
                && object.card.has_subtype("Treasure")
        })
        .count()
}

#[test]
fn foreign_top_offer_keeps_color_and_creates_treasure_only_without_a_cast() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TOP_OFFER)]);
    let p = Player::P0;
    for (name, red) in [("Shock", true), ("Shock", false), ("Forest", false)] {
        let mut g = scenario(p);
        let top = put(&mut g, p.other(), name, Zone::Library);
        let own = g.top_library_card(p).unwrap();
        let source = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, source, None);
        g.state.players[p.index()].mana = if red {
            [0, 0, 0, 1, 0, 0]
        } else {
            [0, 1, 0, 0, 0, 0]
        };
        paid_offer(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Exile);
        assert_eq!(g.top_library_card(p), Some(own));
        let action = cast_action(&g, top);
        let mut declined = g.clone();
        act(&mut declined, Action::FinishResolutionCasts);
        assert_eq!(treasure_count(&declined, p), 1);
        assert_eq!(declined.object_view(top).zone, Zone::Exile);
        if red {
            act(&mut g, action);
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
            pay(&mut g);
            act(&mut g, Action::FinishResolutionCasts);
            settle(&mut g);
            assert_eq!(g.object_view(top).zone, Zone::Graveyard);
            assert_eq!(g.state.players[p.other().index()].life, 18);
            assert_eq!(treasure_count(&g, p), 0);
        } else {
            reject(&mut g, action);
            reject(&mut g, Action::PlayLand { card: top });
        }
    }
}

const FILTERED_FREE_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(1)),
            Instruction::CastOneGraveyardFreeThenExile {
                players: PlayerSet::Controller,
                spell_kinds: 4 | 8,
                maximum_mana_value: 2,
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn filtered_free_graveyard_cast_uses_current_cards_and_pays_mandatory_costs() {
    let fixture = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &FILTERED_FREE_OFFER)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let wrong_owner = put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let too_expensive = put(&mut game, player, "Divination", Zone::Graveyard);
    let wrong_type = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let another = put(&mut game, player, "Shock", Zone::Graveyard);
    let adventure = put(&mut game, player, "Questing Druid", Zone::Graveyard);
    let milled = put(&mut game, player, "Corrupted Conviction", Zone::Library);
    let fodder = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let offer = spawn(&mut game, player, fixture, Zone::Hand);
    cast(&mut game, offer, None);
    paid_offer(&mut game);
    assert_eq!(game.object_view(milled).zone, Zone::Graveyard);
    for object in [wrong_owner, too_expensive, wrong_type, adventure] {
        let action = cast_action(&game, object);
        reject(&mut game, action);
    }

    let mut adventure_cast = game.clone();
    act(
        &mut adventure_cast,
        Action::CastExiledDuringResolution {
            object: game.object_ref(adventure),
            face: CastFace::Adventure,
        },
    );
    if adventure_cast
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut adventure_cast);
    }
    if adventure_cast
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut adventure_cast, Action::FinishResolutionCasts);
    }
    act(&mut adventure_cast, Action::Pass);
    act(&mut adventure_cast, Action::Pass);
    for (effect, adventure_permission) in [
        (ZoneReplacementKind::Exile, false),
        (ZoneReplacementKind::AdventureExile, true),
    ] {
        let mut branch = adventure_cast.clone();
        act(&mut branch, Action::ChooseZoneReplacement { effect });
        settle(&mut branch);
        assert_eq!(branch.object_view(adventure).zone, Zone::Exile);
        assert_eq!(
            branch.can_play_adventure(player, adventure),
            adventure_permission
        );
    }

    let saved = game.snapshot();
    let revision = game.revision();
    let action = cast_action(&game, milled);
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, action);
    assert_eq!(game.snapshot(), indexed.snapshot());
    let object = game.object_ref(fodder);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        let second = cast_action(&game, another);
        reject(&mut game, second);
        act(&mut game, Action::FinishResolutionCasts);
    }
    let payment = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(payment.origin, Zone::Graveyard);
    assert_eq!(payment.method, CastMethod::Free);
    assert_eq!(payment.payment, [0; 6]);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    let mut countered = game.clone();
    let counterspell = put(&mut countered, player, "Negate", Zone::Hand);
    cast(&mut countered, counterspell, Some(Target::Spell(milled)));
    settle(&mut countered);
    assert_eq!(countered.object_view(milled).zone, Zone::Exile);
    assert_eq!(
        countered.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    settle(&mut game);
    assert_eq!(game.object_view(milled).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);

    indexed.restore(&saved).unwrap();
    assert_eq!(
        indexed.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut indexed, Action::FinishResolutionCasts);
    assert_eq!(indexed.object_view(milled).zone, Zone::Graveyard);
}

const REFLEXIVE_OFFER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::PayXReflexive { ability: 1 }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::ManaValueExactly {
                base: &GRAVE_SPELL,
                amount: AmountValue::ChosenX,
                value: None,
            })),
            program: &[Instruction::CastTargetedGraveyardFree],
        },
    ],
    ..CardRules::EMPTY
};

#[test]
fn paid_reflexive_graveyard_cast_binds_x_before_choosing_the_exact_target() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &REFLEXIVE_OFFER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Shock", Zone::Graveyard);
    let opposing = put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let wrong_value = put(&mut game, player.other(), "Divination", Zone::Graveyard);
    let wrong_kind = put(&mut game, player.other(), "Llanowar Elves", Zone::Graveyard);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::ResolutionX { player });
    act(&mut game, Action::ChooseX { value: 1 });

    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert!(declined.state.stack.is_empty());
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    let choose_card = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    for invalid in [wrong_value, wrong_kind] {
        reject(&mut game, choose_card(invalid));
    }
    assert!(game.legal_actions().contains(&choose_card(own)));
    act(&mut game, choose_card(opposing));
    let packet = game.state.stack.last().unwrap();
    assert_eq!(packet.kind, StackKind::TriggeredAbility { ability: 1 });
    assert_eq!(packet.x, Some(1));
    paid_offer(&mut game);
    let unbound = cast_action(&game, own);
    reject(&mut game, unbound);
    let exact = cast_action(&game, opposing);
    act(&mut game, exact);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(&mut game);
    }
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(opposing).zone, Zone::Exile);
    assert_eq!(game.object_view(opposing).owner, player.other());
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
}

const LINK_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::LinkedExileCard {
    ability_origin: None,
}));
const LINK_ABILITY: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: GRAVE_TARGET,
    program: &[Instruction::ExileGraveTargetsLinked],
    sorcery: false,
    once_per_turn: false,
};
const LINKED_BOTTOM_OFFER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        LINK_ABILITY,
        ActivatedAbility {
            targets: LINK_TARGET,
            program: &[Instruction::GrantExiledTargetFreeCastWithBottomReplacement],
            ..LINK_ABILITY
        },
    ],
    ..CardRules::EMPTY
};

fn choose_linked_cast_target(game: &mut Game, target: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::PayCosts { .. }))
    {
        pay(game);
    }
    settle(game);
}

#[test]
fn linked_free_cast_obeys_normal_timing_and_redirects_only_the_selected_route() {
    let fixture = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(fixture, &LINKED_BOTTOM_OFFER)]);
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    let linked = put(&mut game, owner, "Divination", Zone::Graveyard);
    let unlinked = put(&mut game, owner, "Divination", Zone::Exile);
    let source = spawn(&mut game, player, fixture, Zone::Battlefield);
    let announce = |ability| Action::AnnounceActivate {
        card: source,
        ability,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce(1));
    act(&mut game, announce(0));
    choose_linked_cast_target(&mut game, linked);
    assert_eq!(game.object_view(linked).zone, Zone::Exile);
    act(&mut game, announce(1));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(unlinked),
        },
    );
    choose_linked_cast_target(&mut game, linked);

    let bottom = |card| Action::AnnounceExileFreeWithBottomReplacement {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut game, bottom(unlinked));
    let mut end_step = game.clone();
    end_step.state.step = Step::End;
    reject(&mut end_step, bottom(linked));
    act(&mut end_step, Action::Pass);
    act(&mut end_step, Action::Pass);
    assert!(!end_step.has_exile_free_permission(player, linked));

    let linked_object = game.object_ref(linked);
    game.grant_exile_free_permission_until_end(player, linked_object);
    let mut ordinary = game.clone();
    act(
        &mut ordinary,
        Action::AnnounceExileFree {
            card: linked,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(ordinary.object_view(linked).zone, Zone::Graveyard);

    act(&mut game, bottom(linked));
    pay(&mut game);
    let cast = game.state.stack.last().unwrap().cast.unwrap();
    assert!(cast.bottom_on_graveyard);
    assert_eq!(cast.payment, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(linked).zone, Zone::Library);
    assert_eq!(
        game.state.players[owner.index()].library.first(),
        Some(&linked)
    );
    assert_eq!(game.object_view(unlinked).zone, Zone::Exile);
}
