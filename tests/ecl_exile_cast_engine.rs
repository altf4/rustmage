//! Exact exile permissions and current ordered casting continuations.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::{cards::*, engine::*};
fn card(name: &str) -> Card {
    Card::from_name(name).unwrap()
}
fn ready(g: &mut Game, test: impl Fn(&Game) -> bool) {
    for _ in 0..100 {
        if test(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::PayCosts { .. }
                    | Action::FinishTargets
                    | Action::ChooseReplacement { .. }
                    | Action::ArrangeLibrary {
                        destination: LibraryDestination::Top,
                        ..
                    }
            )
        });
    }
    panic!("bounded exile continuation");
}
fn drain(g: &mut Game) {
    ready(g, |g| {
        g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
            && g.state.pending_triggers.is_empty()
    });
}
fn costs(g: &mut Game) {
    for _ in 0..30 {
        if g.state.announcing.is_none() {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::PayCosts { .. }
                    | Action::ChooseCastCost { .. }
                    | Action::BeginOrderedCosts
                    | Action::FinishTargets
            )
        });
    }
    panic!("bounded payment");
}

const HAND_CAST_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorceryOrdinal(1),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CastHandFreeSharingCastType,
            Instruction::IfOfferedCastCommitted { skip: 1 },
            Instruction::CreateTokensWithTemporaryKeywords {
                token: Card::DrakeToken,
                amount: AmountValue::Fixed(1),
                keywords: Keywords::HASTE,
            },
        ],
    }],
    ..CardRules::EMPTY
};

const EMPTY_SPELL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    ..CardRules::EMPTY
};

const HAND_CAST_WITH_SACRIFICE: CardRules = CardRules {
    extras: EXTRA.extras,
    ..EMPTY_SPELL
};

fn cast_from_hand_while_resolving(g: &Game, id: CardId, face: CastFace) -> Action {
    Action::CastFreeDuringResolution {
        object: g.object_ref(id),
        face,
    }
}

fn fallback_drake(g: &Game) -> Option<CardId> {
    g.state.objects.iter().enumerate().find_map(|(id, object)| {
        (object.zone == Zone::Battlefield && object.card == Card::DrakeToken)
            .then_some(id as CardId)
    })
}

#[test]
fn hand_cast_fallback_uses_frozen_types_and_exact_faces_after_a_counter() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &HAND_CAST_OBSERVER),
        (card("Ashling's Command"), &EMPTY_SPELL),
        (card("Grub's Command"), &EMPTY_SPELL),
        (card("Think Twice"), &HAND_CAST_WITH_SACRIFICE),
    ]);
    let player = Player::P0;
    let mut g = scenario(player);
    put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let sacrifice = put(&mut g, player, "Bear Cub", Zone::Battlefield);
    let original = put(&mut g, player, "Ashling's Command", Zone::Hand);
    let equal = put(&mut g, player, "Grub's Command", Zone::Hand);
    let share_kindred = put(&mut g, player, "Firdoch Core", Zone::Hand);
    let wrong_type = put(&mut g, player, "Dragon Fodder", Zone::Hand);
    let adventure = put(&mut g, player, "Frolicking Familiar", Zone::Hand);
    let paid = put(&mut g, player, "Think Twice", Zone::Graveyard);
    let stale = cast_from_hand_while_resolving(&g, paid, CastFace::Normal);
    g.move_object(paid, Zone::Hand);
    let outside = put(&mut g, player, "Opt", Zone::Exile);
    let foreign = put(&mut g, player.other(), "Opt", Zone::Hand);
    let counter = put(&mut g, player.other(), "Negate", Zone::Hand);
    cast(&mut g, original, None);
    ready(&mut g, |g| g.actor() == Some(player.other()));
    cast(&mut g, counter, Some(Target::Spell(original)));
    g.state.players[player.index()].mana = [0; 6];
    ready(&mut g, |g| {
        g.state.pending == Pending::ResolutionCasts { player }
    });
    assert_eq!(g.object_view(original).zone, Zone::Graveyard);
    assert!(g.observe(player.other()).resolution_free_casts.is_none());
    for rejected in [equal, wrong_type, adventure, outside, foreign] {
        let action = cast_from_hand_while_resolving(&g, rejected, CastFace::Normal);
        reject(&mut g, action);
    }
    reject(&mut g, stale);
    let actions = g.legal_actions();
    for (id, face) in [
        (share_kindred, CastFace::Normal),
        (adventure, CastFace::Adventure),
    ] {
        assert!(actions.contains(&cast_from_hand_while_resolving(&g, id, face)));
    }
    let mut declined = g.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    drain(&mut declined);
    let drake = fallback_drake(&declined).unwrap();
    assert!(declined.keywords(drake).contains(Keywords::HASTE));
    assert_eq!(declined.object_view(sacrifice).zone, Zone::Battlefield);
    declined.finish_cleanup();
    assert!(!declined.keywords(drake).contains(Keywords::HASTE));

    let checkpoint = g.snapshot();
    let accept = cast_from_hand_while_resolving(&g, paid, CastFace::Normal);
    let index = actions.iter().position(|action| action == &accept).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(player, g.revision(), index).unwrap();
    act(&mut g, accept);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);
    reject(&mut g, Action::FinishResolutionCasts);
    let cost = g.object_ref(sacrifice);
    for _ in 0..12 {
        if g.state.announcing.is_none() {
            break;
        }
        choose(&mut g, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            ) || *action == (Action::ChooseAdditionalCost { object: cost })
        });
    }
    assert!(g.state.announcing.is_none());
    assert_eq!(g.object_view(sacrifice).zone, Zone::Graveyard);
    assert_eq!(g.object_view(paid).zone, Zone::Stack);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    assert_eq!(
        g.legal_actions()
            .into_iter()
            .filter(|action| *action != Action::Concede)
            .collect::<Vec<_>>(),
        [Action::FinishResolutionCasts]
    );
    act(&mut g, Action::FinishResolutionCasts);
    drain(&mut g);
    assert!(fallback_drake(&g).is_none());
}

#[test]
fn hand_cast_fallback_handles_an_unfundable_choice_and_earlier_cast_history() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &HAND_CAST_OBSERVER),
        (card("Think Twice"), &HAND_CAST_WITH_SACRIFICE),
    ]);
    let player = Player::P1;
    for earlier_cast in [false, true] {
        let mut g = scenario(player);
        if earlier_cast {
            let first = put(&mut g, player, "Aetherize", Zone::Hand);
            cast(&mut g, first, None);
            drain(&mut g);
        }
        let observer = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut g, player, "Aetherize", Zone::Hand);
        let unpaid = put(&mut g, player, "Think Twice", Zone::Hand);
        cast(&mut g, spell, None);
        g.move_object(observer, Zone::Exile);
        if earlier_cast {
            drain(&mut g);
            assert!(fallback_drake(&g).is_none());
        } else {
            ready(&mut g, |g| {
                g.state.pending == Pending::ResolutionCasts { player }
            });
            assert_eq!(
                g.legal_actions()
                    .into_iter()
                    .filter(|action| *action != Action::Concede)
                    .collect::<Vec<_>>(),
                [Action::FinishResolutionCasts]
            );
            act(&mut g, Action::FinishResolutionCasts);
            drain(&mut g);
            assert!(fallback_drake(&g).is_some());
        }
        assert_eq!(g.object_view(unpaid).zone, Zone::Hand);
    }
}

#[test]
fn hand_cast_fallback_uses_announced_x_for_the_trigger_and_zero_for_the_free_spell() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &HAND_CAST_OBSERVER)]);
    let player = Player::P0;
    for x in [0, 2] {
        let mut g = scenario(player);
        put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
        let first = put(&mut g, player, "Finale of Revelation", Zone::Hand);
        let second = put(&mut g, player, "Finale of Revelation", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: first });
        act(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        ready(&mut g, |g| {
            g.state.pending == Pending::ResolutionCasts { player }
        });
        let choice = cast_from_hand_while_resolving(&g, second, CastFace::Normal);
        if x == 0 {
            reject(&mut g, choice);
        } else {
            act(&mut g, choice);
            costs(&mut g);
            let child = g.state.stack.last().unwrap();
            assert_eq!(child.x, Some(0));
            assert_eq!(child.cast.unwrap().payment, [0; 6]);
            assert_eq!(g.object_view(second).zone, Zone::Stack);
        }
        act(&mut g, Action::FinishResolutionCasts);
        drain(&mut g);
        assert_eq!(fallback_drake(&g).is_some(), x == 0);
    }
}

const QUALIFIED_LIBRARY_EXILES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ExileUntilNonlandsCastOneThenHand {
                count: std::num::NonZeroU16::new(2).unwrap(),
                maximum_mana_value: 4,
            },
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    ),
    ..CardRules::EMPTY
};

fn qualified_exile_cast(g: &Game, id: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(id),
        face,
    }
}

const EACH_FIRST_NONLAND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileEachLibraryThroughFirstNonlandCastFree],
    ),
    ..CardRules::EMPTY
};

#[test]
fn each_first_nonland_exile_keeps_lands_and_offers_both_spells_during_one_resolution() {
    let _rules = fixture_rules::activate(&[(card("Opt"), &EACH_FIRST_NONLAND)]);
    let p = Player::P0;
    let opponent = p.other();
    let mut g = scenario(p);
    let outside = put(&mut g, p, "Bear Cub", Zone::Exile);
    let behind = put(&mut g, p, "Bear Cub", Zone::Library);
    let creature = put(&mut g, p, "Hill Giant", Zone::Library);
    let first_land = put(&mut g, p, "Mountain", Zone::Library);
    let counter = put(&mut g, opponent, "Disdainful Stroke", Zone::Library);
    let second_land = put(&mut g, opponent, "Island", Zone::Library);
    let old = qualified_exile_cast(&g, creature, CastFace::Normal);
    let source = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, source, None);
    g.state.players[p.index()].mana = [0; 6];
    ready(&mut g, |g| {
        g.state.pending == Pending::ResolutionCasts { player: p }
    });
    for viewer in [p, opponent] {
        let observation = g.observe(viewer);
        assert!(observation.objects.iter().all(|row| row.id != behind));
        for id in [first_land, second_land, creature, counter] {
            assert!(
                observation
                    .objects
                    .iter()
                    .any(|row| row.id == id && row.zone == Zone::Exile)
            );
        }
    }
    assert_eq!(g.top_library_card(p), Some(behind));
    for id in [outside, first_land, second_land, counter] {
        let invalid = qualified_exile_cast(&g, id, CastFace::Normal);
        reject(&mut g, invalid);
    }
    reject(&mut g, old);
    reject(&mut g, Action::Pass);

    let mut declined = g.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    drain(&mut declined);
    for id in [first_land, second_land, creature, counter] {
        assert_eq!(declined.object_view(id).zone, Zone::Exile);
    }

    let first = qualified_exile_cast(&g, creature, CastFace::Normal);
    let index = g
        .legal_actions()
        .iter()
        .position(|action| action == &first)
        .unwrap();
    let saved = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(p, g.revision(), index).unwrap();
    act(&mut g, first);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    costs(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Stack);
    assert_eq!(g.object_view(source).zone, Zone::Stack);
    assert_eq!(g.state.pending, Pending::ResolutionCasts { player: p });

    let second = qualified_exile_cast(&g, counter, CastFace::Normal);
    act(&mut g, second);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(creature),
        },
    );
    costs(&mut g);
    assert_eq!(g.state.stack.last().unwrap().controller, p);
    assert_eq!(g.object_view(counter).owner, opponent);
    assert_eq!(g.object_view(creature).zone, Zone::Stack);
    assert!(
        g.state
            .stack
            .iter()
            .all(|item| item.cast.unwrap().payment == [0; 6])
    );
    act(&mut g, Action::FinishResolutionCasts);
    drain(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.object_view(counter).zone, Zone::Graveyard);
    for id in [first_land, second_land, outside] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn each_first_nonland_exile_stops_at_empty_libraries_without_a_cast_offer() {
    let _rules = fixture_rules::activate(&[(card("Opt"), &EACH_FIRST_NONLAND)]);
    let mut g = scenario(Player::P1);
    let lands: Vec<_> = g
        .state
        .players
        .iter()
        .flat_map(|player| player.library.iter().copied())
        .collect();
    let source = put(&mut g, Player::P1, "Opt", Zone::Hand);
    cast(&mut g, source, None);
    drain(&mut g);
    assert!(
        g.state
            .players
            .iter()
            .all(|player| player.library.is_empty())
    );
    assert!(
        lands
            .iter()
            .all(|&id| g.object_view(id).zone == Zone::Exile)
    );
}

const REMEMBER_TOP_EXILE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        &[
            Instruction::ExileTopLibraryRemember {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
            },
            Instruction::LoseLifeScaled(PlayerSet::Targeted, AmountValue::RememberedExileManaValue),
            Instruction::IfRememberedExileCardKind {
                kinds: 4 | 8,
                skip: 1,
            },
            Instruction::CastRememberedExileFree,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn remembered_top_exile_prices_the_exact_card_and_checks_its_cast_permission() {
    let _rules = fixture_rules::activate(&[(card("Divination"), &REMEMBER_TOP_EXILE)]);
    let p = Player::P1;
    let opponent = p.other();
    for (revealed, loss, castable) in [
        ("Think Twice", 2, true),
        ("Frolicking Familiar", 3, false),
        ("Forest", 0, false),
    ] {
        let mut g = scenario(p);
        let top = put(&mut g, p, revealed, Zone::Library);
        let unrelated = put(&mut g, p, "Think Twice", Zone::Exile);
        let source = put(&mut g, p, "Divination", Zone::Hand);
        cast(&mut g, source, Some(Target::Player(opponent)));

        let mut illegal = g.clone();
        illegal.state.players[opponent.index()].hexproof_until_end_turn = true;
        drain(&mut illegal);
        assert_eq!(illegal.object_view(top).zone, Zone::Library);
        assert_eq!(illegal.state.players[opponent.index()].life, 20);

        if castable {
            ready(&mut g, |g| {
                g.state.pending == Pending::ResolutionCasts { player: p }
            });
            assert_eq!(g.state.players[opponent.index()].life, 20 - loss);
            let invalid = qualified_exile_cast(&g, unrelated, CastFace::Normal);
            reject(&mut g, invalid);
            let valid = qualified_exile_cast(&g, top, CastFace::Normal);
            act(&mut g, valid);
            costs(&mut g);
            assert_eq!(g.object_view(top).zone, Zone::Stack);
            act(&mut g, Action::FinishResolutionCasts);
        }
        drain(&mut g);
        assert_eq!(g.state.players[opponent.index()].life, 20 - loss);
        assert_eq!(
            g.object_view(top).zone,
            if castable {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
        assert_eq!(g.object_view(unrelated).zone, Zone::Exile);
    }
}

#[test]
fn qualified_library_exiles_commit_once_and_keep_the_declined_hit_in_exile() {
    let _rules = fixture_rules::activate(&[
        (card("Opt"), &QUALIFIED_LIBRARY_EXILES),
        (card("Hill Giant"), &EXTRA),
    ]);
    let p = Player::P0;
    let mut g = scenario(p);
    let sacrifice = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let unrelated = put(&mut g, p, "Bear Cub", Zone::Exile);
    let buried = put(&mut g, p, "Bear Cub", Zone::Library);
    let second = put(&mut g, p, "Tony Stark", Zone::Library);
    let expensive = put(&mut g, p, "Muldrotha, the Gravetide", Zone::Library);
    let first = put(&mut g, p, "Hill Giant", Zone::Library);
    let land = put(&mut g, p, "Swamp", Zone::Library);
    let stale = qualified_exile_cast(&g, first, CastFace::Normal);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    ready(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });

    let buried_reference = g.object_ref(buried);
    g.remember_private_library_top(p, p, buried_reference);
    for viewer in [p, p.other()] {
        let view = g.observe(viewer);
        for id in [first, second, expensive, land] {
            assert!(
                view.objects
                    .iter()
                    .any(|row| row.id == id && row.zone == Zone::Exile)
            );
        }
    }
    let valid = qualified_exile_cast(&g, first, CastFace::Normal);
    let second_back = qualified_exile_cast(&g, second, CastFace::Back);
    assert!(g.legal_actions().contains(&second_back));
    reject(&mut g, stale);
    for id in [land, expensive, unrelated, buried] {
        let invalid = qualified_exile_cast(&g, id, CastFace::Normal);
        reject(&mut g, invalid);
    }
    let saved = g.snapshot();
    let mut expected_bottom = [land, expensive];
    let mut rng = g.state.rng;
    rng.shuffle(&mut expected_bottom);
    let mut declined = g.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    let hand_choice = declined.observe(p).milled_choice.unwrap();
    assert_eq!(
        hand_choice.candidates,
        [g.object_ref(first), g.object_ref(second)]
    );
    assert!(declined.observe(p.other()).milled_choice.is_none());
    assert_eq!(declined.state.players[p.index()].life, 20);
    reject(&mut declined, Action::FinishMilledSelection);
    let selection = Action::SelectMilled {
        object: declined.object_ref(second),
    };
    let mut indexed = declined.clone();
    let index = declined
        .legal_actions()
        .iter()
        .position(|a| a == &selection)
        .unwrap();
    indexed.apply_index(p, declined.revision(), index).unwrap();
    act(&mut declined, selection);
    assert_eq!(indexed.snapshot(), declined.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    assert_eq!(declined.object_view(first).zone, Zone::Exile);
    assert_eq!(declined.object_view(second).zone, Zone::Hand);

    g.state.players[p.index()].mana = [0; 6];
    act(&mut g, valid);
    reject(&mut g, Action::FinishResolutionCasts);
    let cost_object = g.object_ref(sacrifice);
    for _ in 0..12 {
        if g.state.announcing.is_none() {
            break;
        }
        choose(&mut g, |action| {
            matches!(
                action,
                Action::BeginOrderedCosts | Action::ChooseCastCost { .. } | Action::PayCosts { .. }
            ) || *action
                == (Action::ChooseAdditionalCost {
                    object: cost_object,
                })
        });
    }
    assert!(g.state.announcing.is_none());
    assert_eq!(g.object_view(sacrifice).zone, Zone::Graveyard);
    assert_eq!(g.object_view(first).zone, Zone::Stack);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    assert_eq!(g.object_view(second).zone, Zone::Exile);
    reject(&mut g, second_back);
    act(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert_eq!(g.object_view(first).zone, Zone::Stack);

    for branch in [&mut g, &mut declined] {
        assert_eq!(branch.state.players[p.index()].life, 21);
        let library = &branch.state.players[p.index()].library;
        assert_eq!(library.last(), Some(&buried));
        assert_eq!(&library[..2], &expected_bottom);
        assert_eq!(branch.object_view(unrelated).zone, Zone::Exile);
        assert!(branch.state.known_hand.contains(&branch.object_ref(second)));
        assert_eq!(
            branch.observe(p).known_library_top[p.index()]
                .unwrap()
                .object,
            buried_reference
        );
        assert!(branch.observe(p.other()).known_library_top[p.index()].is_none());
        drain(branch);
    }
    assert_eq!(g.object_view(first).zone, Zone::Battlefield);
}

#[test]
fn qualified_library_exiles_take_one_even_if_neither_card_can_be_cast() {
    let _rules = fixture_rules::activate(&[
        (card("Opt"), &QUALIFIED_LIBRARY_EXILES),
        (card("Hill Giant"), &EXTRA),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let second = put(&mut g, p, "Disenchant", Zone::Library);
    let first = put(&mut g, p, "Hill Giant", Zone::Library);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert!(matches!(g.state.pending, Pending::MilledSelection { player } if player == p));
    let view = g.observe(p).milled_choice.unwrap();
    assert_eq!(view.candidates, [g.object_ref(first), g.object_ref(second)]);
    let object = g.object_ref(first);
    act(&mut g, Action::SelectMilled { object });
    drain(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Hand);
    assert_eq!(g.object_view(second).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 21);
}

#[test]
fn qualified_library_exiles_with_one_or_zero_hits_finish_without_an_extra_hand_choice() {
    let _rules = fixture_rules::activate(&[(card("Opt"), &QUALIFIED_LIBRARY_EXILES)]);
    let p = Player::P0;
    for accept in [None, Some(false), Some(true)] {
        let mut g = scenario(p);
        let original = g.state.players[p.index()].library.clone();
        let single = accept.map(|_| put(&mut g, p, "Bear Cub", Zone::Library));
        let spell = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, spell, None);
        if let (Some(single), Some(accept)) = (single, accept) {
            ready(&mut g, |g| {
                matches!(g.state.pending, Pending::ResolutionCasts { .. })
            });
            if accept {
                let action = qualified_exile_cast(&g, single, CastFace::Normal);
                act(&mut g, action);
                costs(&mut g);
            }
            act(&mut g, Action::FinishResolutionCasts);
        }
        drain(&mut g);
        let mut returned = g.state.players[p.index()].library.clone();
        returned.sort_unstable();
        assert_eq!(returned, original);
        if let (Some(single), Some(accept)) = (single, accept) {
            assert_eq!(
                g.object_view(single).zone,
                if accept {
                    Zone::Battlefield
                } else {
                    Zone::Hand
                }
            );
        }
        assert_eq!(g.state.players[p.index()].life, 21);
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            assert!(view.known_library_top[p.index()].is_none());
            if single.is_none() {
                assert_eq!(view.zone_reveals.len(), original.len());
            }
        }
    }
}

const BRE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ExileNonlandLifeFreeCast]),
    ..CardRules::EMPTY
};
#[test]
fn immediate_nonland_cast_includes_equal_life_gain_and_uncast_card_goes_to_hand() {
    let _scope = fixture_rules::activate(&[(card("Opt"), &BRE)]);
    for p in [Player::P0, Player::P1] {
        for gained in [1, 2, 3] {
            for accept in [false, true] {
                let mut g = scenario(p);
                g.state.players[p.index()].life_gained_this_turn = gained;
                let offered = put(&mut g, p, "Bear Cub", Zone::Library);
                let land = put(&mut g, p, "Forest", Zone::Library);
                let spell = put(&mut g, p, "Opt", Zone::Hand);
                cast(&mut g, spell, None);
                ready(&mut g, |g| {
                    matches!(g.state.pending, Pending::ResolutionCasts { .. })
                });
                let action = Action::CastExiledDuringResolution {
                    object: g.object_ref(offered),
                    face: CastFace::Normal,
                };
                assert_eq!(g.legal_actions().contains(&action), gained >= 2);
                assert_eq!(g.object_view(land).zone, Zone::Exile);
                if accept && gained >= 2 {
                    g.state.players[p.index()].mana = [0; 6];
                    act(&mut g, action);
                    costs(&mut g);
                }
                act(&mut g, Action::FinishResolutionCasts);
                drain(&mut g);
                assert_eq!(
                    g.object_view(offered).zone,
                    if accept && gained >= 2 {
                        Zone::Battlefield
                    } else {
                        Zone::Hand
                    }
                );
                if !accept || gained < 2 {
                    assert!(g.state.known_hand.contains(&g.object_ref(offered)));
                }
            }
        }
    }
}
const HARVEST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileUntilManaValueFreeCast {
            players: PlayerSet::Opponent,
            minimum: 5,
        }],
    ),
    ..CardRules::EMPTY
};
const EXILE_AND_EXCLUDE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileEachUntilNonlandCastRemainingFree { maximum_casts: 2 }],
    ),
    ..CardRules::EMPTY
};

#[test]
fn opponent_excludes_one_exact_exile_before_an_optional_free_cast() {
    let _rules = fixture_rules::activate(&[(card("Opt"), &EXILE_AND_EXCLUDE)]);
    for p in [Player::P0, Player::P1] {
        let opponent = p.other();
        let mut g = scenario(p);
        let unrelated = put(&mut g, p, "Shock", Zone::Exile);
        let own = put(&mut g, p, "Corrupted Conviction", Zone::Library);
        let own_land = put(&mut g, p, "Swamp", Zone::Library);
        let theirs = put(&mut g, opponent, "Bear Cub", Zone::Library);
        let their_land = put(&mut g, opponent, "Forest", Zone::Library);
        let spell = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, spell, None);
        ready(
            &mut g,
            |g| matches!(g.state.pending, Pending::EffectChoice { player } if player == opponent),
        );
        for viewer in [p, opponent] {
            let public = g.observe(viewer);
            for id in [own, own_land, theirs, their_land] {
                assert!(
                    public
                        .objects
                        .iter()
                        .any(|o| o.id == id && o.zone == Zone::Exile)
                );
            }
        }
        for id in [unrelated, own_land, their_land] {
            let ineligible = Action::ChooseEffectObject {
                object: g.object_ref(id),
            };
            reject(&mut g, ineligible);
        }
        let exclude_own = Action::ChooseEffectObject {
            object: g.object_ref(own),
        };
        let exclude_theirs = Action::ChooseEffectObject {
            object: g.object_ref(theirs),
        };
        let available = g.legal_actions();
        assert_eq!(
            available
                .iter()
                .filter(|a| matches!(a, Action::ChooseEffectObject { .. }))
                .count(),
            2
        );
        assert!(available.contains(&exclude_theirs));
        let index = available.iter().position(|a| a == &exclude_own).unwrap();
        let checkpoint = g.snapshot();
        let mut indexed = g.clone();
        indexed
            .apply_index(opponent, indexed.revision(), index)
            .unwrap();
        act(&mut g, exclude_own);
        assert_eq!(indexed.snapshot(), g.snapshot());
        assert_eq!(g.actor(), Some(p));
        reject(&mut g, Action::Pass);
        let free = Action::CastExiledDuringResolution {
            object: g.object_ref(theirs),
            face: CastFace::Normal,
        };
        g.state.players[p.index()].mana = [0; 6];
        act(&mut g, free);
        costs(&mut g);
        assert_eq!(g.object_view(theirs).zone, Zone::Stack);
        act(&mut g, Action::FinishResolutionCasts);
        drain(&mut g);
        assert_eq!(g.object_view(theirs).zone, Zone::Battlefield);
        assert_eq!(g.object_view(theirs).controller, p);
        for id in [own, own_land, their_land, unrelated] {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, exclude_theirs);
        let cast_with_no_sacrifice = Action::CastExiledDuringResolution {
            object: indexed.object_ref(own),
            face: CastFace::Normal,
        };
        reject(&mut indexed, cast_with_no_sacrifice);
        act(&mut indexed, Action::FinishResolutionCasts);
        drain(&mut indexed);
        assert_eq!(indexed.object_view(own).zone, Zone::Exile);
        assert_eq!(indexed.object_view(theirs).zone, Zone::Exile);
    }
}

#[test]
fn only_lands_exiled_leaves_no_exclusion_or_free_cast_prompt() {
    let _rules = fixture_rules::activate(&[(card("Opt"), &EXILE_AND_EXCLUDE)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    drain(&mut g);
    assert!(
        g.state
            .players
            .iter()
            .all(|player| player.library.is_empty())
    );
    assert_eq!(
        g.observe(p)
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Exile)
            .count(),
        16
    );
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}
#[test]
fn cumulative_library_exile_grants_exact_free_casts_until_end_without_land_plays() {
    let _scope = fixture_rules::activate(&[(card("Opt"), &HARVEST)]);
    let mut g = scenario(Player::P0);
    let stop = put(&mut g, Player::P1, "Gigantosaurus", Zone::Library);
    let cub = put(&mut g, Player::P1, "Bear Cub", Zone::Library);
    let land = put(&mut g, Player::P1, "Forest", Zone::Library);
    let spell = put(&mut g, Player::P0, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    drain(&mut g);
    for id in [stop, cub, land] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert!(
            g.state
                .exile_permissions
                .iter()
                .any(|p| p.object == g.object_ref(id)
                    && p.without_paying_mana_cost
                    && p.expiry == ExilePlayExpiry::Turn(g.state.turn))
        );
    }
    reject(&mut g, Action::PlayLand { card: land });
    g.state.players[0].mana = [0; 6];
    act(
        &mut g,
        Action::AnnounceExileFree {
            card: cub,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    costs(&mut g);
    drain(&mut g);
    assert_eq!(g.object_view(cub).zone, Zone::Battlefield);
    assert_eq!(g.object_view(cub).controller, Player::P0);
}
const HAND: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::RevealHandForControlledCast(
            AmountValue::Fixed(2),
        )],
    }],
    ..CardRules::EMPTY
};
fn hand_setup(g: &mut Game) -> (CardId, CardId, CardId) {
    let a = put(g, Player::P1, "Shock", Zone::Hand);
    let b = put(g, Player::P1, "Bear Cub", Zone::Hand);
    put(g, Player::P1, "Hill Giant", Zone::Hand);
    let source = put(g, Player::P0, "Short Bow", Zone::Hand);
    cast(g, source, None);
    ready(g, |g| matches!(g.state.pending, Pending::Targets { .. }));
    act(
        g,
        Action::ChooseTarget {
            target: Target::Player(Player::P1),
        },
    );
    ready(g, |g| {
        matches!(
            g.state.pending,
            Pending::HandCardChoice { player: Player::P1 }
        )
    });
    (source, a, b)
}
#[test]
fn private_hand_subset_is_owned_then_grants_control_duration_instant_cast_with_any_mana() {
    let _scope = fixture_rules::activate(&[(card("Short Bow"), &HAND)]);
    let mut parent = scenario(Player::P0);
    let (source, a, b) = hand_setup(&mut parent);
    assert!(parent.observe(Player::P0).hand_choice.is_none());
    let object = Some(parent.object_ref(a));
    act(&mut parent, Action::ChooseHandCard { object });
    assert!(!parent.state.known_hand.contains(&parent.object_ref(a)));
    let saved = parent.snapshot();
    let action = Action::ChooseHandCard {
        object: Some(parent.object_ref(b)),
    };
    let index = parent
        .legal_actions()
        .iter()
        .position(|a| a == &action)
        .unwrap();
    let rev = parent.revision();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    drop(parent);
    raw.apply(Player::P1, action.clone()).unwrap();
    indexed.apply_index(Player::P1, rev, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert!(raw.state.known_hand.contains(&raw.object_ref(a)));
    assert!(raw.observe(Player::P0).hand_choice.is_some());
    let object = Some(raw.object_ref(a));
    act(&mut raw, Action::ChooseHandCard { object });
    drain(&mut raw);
    assert!(
        raw.state
            .exile_permissions
            .iter()
            .any(|p| p.source == Some(raw.object_ref(source)) && p.object == raw.object_ref(a))
    );
    let mut broken = raw.clone();
    broken.change_controller(broken.object_ref(source), Player::P1);
    broken.change_controller(broken.object_ref(source), Player::P0);
    assert!(!broken.can_cast_exiled_card(Player::P0, a));
    raw.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    act(&mut raw, Action::AnnounceExile { card: a });
    act(
        &mut raw,
        Action::ChooseTarget {
            target: Target::Player(Player::P1),
        },
    );
    costs(&mut raw);
    drain(&mut raw);
    assert_eq!(raw.state.players[1].life, 18);
    assert_eq!(raw.object_view(a).zone, Zone::Graveyard);
    indexed.restore(&saved).unwrap();
    assert!(indexed.observe(Player::P0).hand_choice.is_none());
}
const COUNTER_LINK: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LinkedExileCreatureCounterCasting(3)],
    }],
    ..CardRules::EMPTY
};
const FILTER: SacrificeFilter = SacrificeFilter {
    kinds: 1,
    keywords: Keywords::NONE,
    source_only: false,
    nonland: false,
    other: false,
    tokens: None,
    artifact_enchantment_or_token: false,
    subtype: None,
};
const EXTRA: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: FILTER,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
fn link(g: &mut Game, source: CardId, exiled: CardId) {
    let row = LinkedExileView {
        source: g.object_ref(source),
        exiled: g.object_ref(exiled),
        ability_origin: g.copy_ability_origin(g.object_ref(source)),
        acquired_link_cohort: None,
        exiled_turn: g.state.turn,
    };
    g.state
        .linked_choices
        .get_or_insert_default()
        .links
        .push(row);
}
#[test]
fn linked_counter_permission_keeps_mana_and_printed_sacrifice_cost_in_either_payment_order() {
    let _scope = fixture_rules::activate(&[
        (card("Bear Cub"), &COUNTER_LINK),
        (card("Hill Giant"), &EXTRA),
    ]);
    for counters_first in [false, true] {
        let mut g = scenario(Player::P0);
        let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
        let donor = put(&mut g, Player::P0, "Llanowar Elves", Zone::Battlefield);
        g.add_counter(donor, CounterKind::MinusOne, 2);
        g.add_counter(donor, CounterKind::Charge, 1);
        g.state.objects[donor as usize].growth.toughness = 5;
        let exiled = put(&mut g, Player::P0, "Hill Giant", Zone::Exile);
        link(&mut g, source, exiled);
        g.state.players[0].mana = [0; 6];
        let reference = g.object_ref(source);
        let announcement = Action::AnnounceLinkedExileCounterCost {
            card: exiled,
            source: reference,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        reject(&mut g, announcement);
        g.state.players[0].mana = [0, 0, 0, 1, 0, 3];
        act(
            &mut g,
            Action::AnnounceLinkedExileCounterCost {
                card: exiled,
                source: reference,
                face: CastFace::Normal,
                flash_surcharge: false,
            },
        );
        act(&mut g, Action::BeginOrderedCosts);
        let first = g
            .state
            .announcing
            .as_ref()
            .unwrap()
            .cast_costs
            .as_ref()
            .unwrap()
            .clauses
            .iter()
            .position(|row| {
                if counters_first {
                    matches!(row.clause, CastCostClause::OriginCounters(_))
                } else {
                    row.clause == CastCostClause::Additional
                }
            })
            .unwrap() as u16;
        act(&mut g, Action::ChooseCastCost { clause: first });
        for _ in 0..30 {
            if g.state.announcing.is_none() {
                break;
            }
            match g.state.pending {
                Pending::CastCosts { .. } => {
                    choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }));
                }
                Pending::AdditionalCost { .. } => {
                    if g.state
                        .announcing
                        .as_ref()
                        .unwrap()
                        .counter_cost_spec()
                        .is_some()
                    {
                        choose(
                            &mut g,
                            |a| matches!(a,Action::ChooseCreatureCounterCost{object,..}if object.card==donor),
                        );
                    } else {
                        let object = g.object_ref(source);
                        act(&mut g, Action::ChooseAdditionalCost { object });
                    }
                }
                Pending::PayCosts { .. } => pay(&mut g),
                _ => panic!("linked payment {:?}", g.state.pending),
            }
        }
        drain(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.counter_count(donor, CounterKind::MinusOne), 0);
        assert_eq!(g.counter_count(donor, CounterKind::Charge), 0);
        assert_eq!(g.object_view(exiled).zone, Zone::Battlefield);
    }
}
const FREE_LINK: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::LinkedExileFreeCastBySubtypeUnion(&[
            "Bear", "Elf",
        ])],
    }],
    ..CardRules::EMPTY
};
#[test]
fn linked_free_cast_is_same_turn_source_scoped_and_quota_consumes_only_committed_cast() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &FREE_LINK)]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
    put(&mut g, Player::P0, "Llanowar Elves", Zone::Battlefield);
    let first = put(&mut g, Player::P1, "Llanowar Elves", Zone::Exile);
    let second = put(&mut g, Player::P1, "Llanowar Elves", Zone::Exile);
    link(&mut g, source, first);
    link(&mut g, source, second);
    let source = g.object_ref(source);
    let action = Action::AnnounceLinkedFree {
        card: first,
        source,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    assert!(g.legal_actions().contains(&action));
    let saved = g.snapshot();
    act(&mut g, action);
    assert!(g.observe(Player::P0).linked_free_cast_uses.is_empty());
    costs(&mut g);
    assert_eq!(g.observe(Player::P0).linked_free_cast_uses.len(), 1);
    drain(&mut g);
    reject(
        &mut g,
        Action::AnnounceLinkedFree {
            card: second,
            source,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    g.restore(&saved).unwrap();
    g.state.turn += 1;
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::AnnounceLinkedFree { .. }))
    );
}
const DREAM: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::MarkCastDreamExile],
    }],
    ..CardRules::EMPTY
};
const DREAM_CAST: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::CastOwnedDreamCard]),
    ..CardRules::EMPTY
};
#[test]
fn dream_mark_survives_source_departure_and_attack_window_uses_owned_cards_and_one_cast() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &DREAM), (card("Opt"), &DREAM_CAST)]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, Player::P0, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Player::P1)));
    ready(&mut g, |g| !g.observe(Player::P0).dream_exiles.is_empty());
    g.move_object(source, Zone::Graveyard);
    drain(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.counter_count(spell, CounterKind::Dream), 1);
    let foreign = put(&mut g, Player::P1, "Llanowar Elves", Zone::Exile);
    g.add_counter(foreign, CounterKind::Dream, 1);
    let other = put(&mut g, Player::P0, "Llanowar Elves", Zone::Exile);
    g.add_counter(other, CounterKind::Dream, 1);
    let open = put(&mut g, Player::P0, "Opt", Zone::Hand);
    cast(&mut g, open, None);
    ready(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    let object = g.object_ref(foreign);
    reject(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    let object = g.object_ref(other);
    act(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    costs(&mut g);
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a, Action::CastExiledDuringResolution { .. }))
    );
    act(&mut g, Action::FinishResolutionCasts);
    drain(&mut g);
    assert_eq!(g.object_view(other).zone, Zone::Battlefield);
    assert_eq!(g.counter_count(other, CounterKind::Dream), 0);
}

#[test]
fn dream_competing_adventure_and_omen_replacements_have_owned_distinct_completion() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &DREAM)]);
    for omen in [false, true] {
        let mut parent = scenario(Player::P0);
        let provider = put(&mut parent, Player::P0, "Bear Cub", Zone::Battlefield);
        let name = if omen {
            "Whirlwing Stormbrood // Dynamic Soar"
        } else {
            "Bilbo Baggins, Burglar // Take a Glance"
        };
        let spell = put(&mut parent, Player::P0, name, Zone::Hand);
        if omen {
            act(&mut parent, Action::AnnounceOmen { card: spell });
            act(
                &mut parent,
                Action::ChooseTarget {
                    target: Target::Card(provider),
                },
            );
        } else {
            act(&mut parent, Action::AnnounceAdventure { card: spell });
        }
        ready(&mut parent, |g| {
            matches!(g.state.pending, Pending::ZoneReplacement { .. })
        });
        let other = if omen {
            ZoneReplacementKind::OmenShuffle
        } else {
            ZoneReplacementKind::AdventureExile
        };
        let choice = parent.zone_choice_view(Player::P0).unwrap();
        assert!(choice.choices.contains(&other));
        assert!(choice.choices.contains(&ZoneReplacementKind::DreamExile));
        let action = Action::ChooseZoneReplacement {
            effect: ZoneReplacementKind::DreamExile,
        };
        let index = parent
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let revision = parent.revision();
        let saved = parent.snapshot();
        let mut raw = parent.clone();
        let mut indexed = parent.clone();
        let mut other_branch = parent.clone();
        drop(parent);
        assert_eq!(
            raw.apply(Player::P1, action.clone()),
            Err(Error::WrongActor)
        );
        assert_eq!(raw.snapshot(), saved);
        raw.apply(Player::P0, action).unwrap();
        indexed.apply_index(Player::P0, revision, index).unwrap();
        drain(&mut raw);
        drain(&mut indexed);
        assert_eq!(raw.snapshot(), indexed.snapshot());
        assert_eq!(raw.object_view(spell).zone, Zone::Exile);
        assert_eq!(raw.counter_count(spell, CounterKind::Dream), 1);
        other_branch.restore(&saved).unwrap();
        act(
            &mut other_branch,
            Action::ChooseZoneReplacement { effect: other },
        );
        drain(&mut other_branch);
        assert_eq!(other_branch.counter_count(spell, CounterKind::Dream), 0);
        assert_eq!(
            other_branch.object_view(spell).zone,
            if omen { Zone::Library } else { Zone::Exile }
        );
        if !omen {
            assert!(other_branch.can_play_adventure(Player::P0, spell));
            assert!(!raw.can_play_adventure(Player::P0, spell));
        }
    }
}
#[test]
fn dream_mark_never_exiles_a_countered_or_illegal_target_spell() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &DREAM)]);
    for countered in [false, true] {
        let mut g = scenario(Player::P0);
        put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
        let victim = put(&mut g, Player::P1, "Llanowar Elves", Zone::Battlefield);
        let spell = put(&mut g, Player::P0, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(victim)));
        ready(&mut g, |g| !g.observe(Player::P0).dream_exiles.is_empty());
        if countered {
            let counter = put(&mut g, Player::P0, "Negate", Zone::Hand);
            cast(&mut g, counter, Some(Target::Spell(spell)));
        } else {
            g.move_object(victim, Zone::Graveyard);
        }
        drain(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        assert_eq!(g.counter_count(spell, CounterKind::Dream), 0);
        assert!(g.observe(Player::P0).dream_exiles.is_empty());
    }
}
#[test]
fn source_bound_cast_permission_requires_the_exiled_card_to_be_an_instant_or_sorcery() {
    let _scope = fixture_rules::activate(&[(card("Short Bow"), &HAND)]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Short Bow", Zone::Battlefield);
    let adventure = put(
        &mut g,
        Player::P1,
        "Bilbo Baggins, Burglar // Take a Glance",
        Zone::Exile,
    );
    g.grant_source_bound_exile_cast(g.object_ref(source), Player::P0, g.object_ref(adventure));
    assert!(
        !g.state
            .exile_permissions
            .iter()
            .any(|p| p.object == g.object_ref(adventure))
    );
    reject(&mut g, Action::AnnounceAdventure { card: adventure });
    reject(&mut g, Action::AnnounceExile { card: adventure });
}

fn pay_origin_counters(g: &mut Game, donor: CardId, counter: CounterKind) {
    for _ in 0..30 {
        if g.state.announcing.is_none() {
            return;
        }
        match g.state.pending {
            Pending::PayCosts { .. } => {
                if g.legal_actions().contains(&Action::BeginOrderedCosts) {
                    act(g, Action::BeginOrderedCosts);
                } else {
                    pay(g);
                }
            }
            Pending::CastCosts { .. } => choose(g, |a| matches!(a, Action::ChooseCastCost { .. })),
            Pending::AdditionalCost { .. } => {
                let object = g.object_ref(donor);
                act(g, Action::ChooseCreatureCounterCost { object, counter });
            }
            _ => panic!("origin counter payment {:?}", g.state.pending),
        }
    }
    panic!("bounded origin counter payment");
}
#[test]
fn linked_counter_permission_reserves_counters_against_mana_abilities() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &COUNTER_LINK)]);
    for amount in [7, 8] {
        let mut g = scenario(Player::P0);
        let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
        let donor = put(
            &mut g,
            Player::P0,
            "Ramos, Dragon Engine",
            Zone::Battlefield,
        );
        g.add_counter(donor, CounterKind::PlusOne, amount);
        let spell = put(&mut g, Player::P0, "Grizzly Bears", Zone::Exile);
        link(&mut g, source, spell);
        g.state.players[0].mana = [0; 6];
        let action = Action::AnnounceLinkedExileCounterCost {
            card: spell,
            source: g.object_ref(source),
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        reject(&mut g, action.clone());
        choose(
            &mut g,
            |a| matches!(a, Action::ActivateMana { card, .. } if *card == donor),
        );
        if amount == 7 {
            reject(&mut g, action);
            continue;
        }
        act(&mut g, action);
        assert_eq!(g.counter_count(donor, CounterKind::PlusOne), 3);
        pay_origin_counters(&mut g, donor, CounterKind::PlusOne);
        assert_eq!(g.counter_count(donor, CounterKind::PlusOne), 0);
        drain(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    }
}
#[test]
fn linked_counter_permission_preserves_declared_x_and_requires_existing_counters() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &COUNTER_LINK)]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, Player::P0, "Wildwood Scourge", Zone::Exile);
    link(&mut g, source, spell);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 4];
    let action = Action::AnnounceLinkedExileCounterCost {
        card: spell,
        source: g.object_ref(source),
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut g, action.clone());
    g.add_counter(source, CounterKind::Flying, 3);
    act(&mut g, action);
    assert!(g.x_choice().unwrap().contains(4));
    assert!(!g.x_choice().unwrap().contains(5));
    reject(&mut g, Action::ChooseX { value: 5 });
    act(&mut g, Action::ChooseX { value: 4 });
    pay_origin_counters(&mut g, source, CounterKind::Flying);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    drain(&mut g);
    assert_eq!(g.counter_count(spell, CounterKind::PlusOne), 4);
    assert_eq!(g.counter_count(source, CounterKind::Flying), 0);
}

#[test]
fn linked_counter_shortfall_rejects_without_spending_interchangeable_lands() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &COUNTER_LINK)]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
    g.add_counter(source, CounterKind::Flying, 2);
    let spell = put(&mut g, Player::P0, "Grizzly Bears", Zone::Exile);
    link(&mut g, source, spell);
    for _ in 0..12 {
        put(&mut g, Player::P0, "Forest", Zone::Battlefield);
    }
    g.state.players[0].mana = [0; 6];
    let source = g.object_ref(source);
    reject(
        &mut g,
        Action::AnnounceLinkedExileCounterCost {
            card: spell,
            source,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
}

const COUNTER_MANA_LINK: CardRules = CardRules {
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 2, 0,
        ]))],
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        activation_put_counters: &[(0, CounterKind::Flying, 1)],
        ..CardExtras::EMPTY
    },
    ..COUNTER_LINK
};
const COST_COUNTER_DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::Counters {
                filter: ReplacementFilter::Permanent,
                kind: None,
                factor: 2,
                add: 0,
                effects_only: false,
            },
        )],
    }],
    extras: &CardExtras {
        replacement_effects: &[ReplacementSpec::Counters {
            filter: ReplacementFilter::Permanent,
            kind: None,
            factor: 2,
            add: 0,
            effects_only: false,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const NO_COUNTERS: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CounterProhibition(1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn linked_counter_shortfall_can_be_repaired_by_a_mana_ability() {
    let _scope = fixture_rules::activate(&[
        (card("Bear Cub"), &COUNTER_MANA_LINK),
        (card("Short Bow"), &COST_COUNTER_DOUBLER),
        (card("Goldvein Pick"), &NO_COUNTERS),
    ]);
    for (initial, provider, succeeds) in [
        (2, None, true),
        (1, Some("Short Bow"), true),
        (1, Some("Doubling Season"), false),
        (2, Some("Goldvein Pick"), false),
    ] {
        let mut g = scenario(Player::P0);
        let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
        g.add_counter(source, CounterKind::Flying, initial);
        if let Some(provider) = provider {
            put(&mut g, Player::P0, provider, Zone::Battlefield);
        }
        let spell = put(&mut g, Player::P0, "Grizzly Bears", Zone::Exile);
        link(&mut g, source, spell);
        g.state.players[0].mana = [0; 6];
        let origin = g.object_ref(source);
        let cast = Action::AnnounceLinkedExileCounterCost {
            card: spell,
            source: origin,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        reject(&mut g, cast.clone());
        if !succeeds && provider == Some("Goldvein Pick") {
            reject(
                &mut g,
                Action::ActivateMana {
                    card: source,
                    ability: 0,
                    counter_payment: Counters::default(),
                    payment: [0; 6],
                    production: [0, 0, 0, 0, 2, 0],
                },
            );
            continue;
        }
        choose(
            &mut g,
            |a| matches!(a, Action::ActivateMana { card, .. } if *card == source),
        );
        if !succeeds {
            reject(&mut g, cast);
            continue;
        }
        act(&mut g, cast);
        assert_eq!(g.counter_count(source, CounterKind::Flying), 3);
        pay_origin_counters(&mut g, source, CounterKind::Flying);
        drain(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::Flying), 0);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
    }
}

#[test]
fn linked_counter_cast_uses_the_selected_modal_creature_face_and_its_full_cost() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &COUNTER_LINK)]);
    for face in [CastFace::Normal, CastFace::Back] {
        for counters_first in [false, true] {
            let mut g = scenario(Player::P0);
            let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
            g.add_counter(source, CounterKind::Charge, 3);
            let spell = put(
                &mut g,
                Player::P0,
                "Bruce Banner // The Incredible Hulk",
                Zone::Exile,
            );
            link(&mut g, source, spell);
            let physical = g.state.objects[spell as usize].card;
            let definition = match face {
                CastFace::Normal => physical,
                CastFace::Back => physical.back_face().unwrap(),
                _ => unreachable!(),
            };
            let action = Action::AnnounceLinkedExileCounterCost {
                card: spell,
                source: g.object_ref(source),
                face,
                flash_surcharge: false,
            };
            let payment = match face {
                CastFace::Normal => [0, 1, 0, 0, 0, 0],
                CastFace::Back => [0, 0, 0, 2, 2, 2],
                _ => unreachable!(),
            };
            g.state.players[0].mana = payment;
            // A blue mana casts the front but cannot pay the chosen back face.
            if face == CastFace::Back {
                g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
                reject(&mut g, action.clone());
                assert!(
                    g.legal_actions()
                        .contains(&Action::AnnounceLinkedExileCounterCost {
                            card: spell,
                            source: g.object_ref(source),
                            face: CastFace::Normal,
                            flash_surcharge: false,
                        })
                );
                g.state.players[0].mana = payment;
            }
            act(&mut g, action);
            let packet = &g.state.announcing.as_ref().unwrap().item;
            assert_eq!(packet.source_identity().unwrap().1, definition);
            assert_eq!(packet.cast.unwrap().face, face);
            assert_eq!(packet.cast.unwrap().origin, Zone::Exile);
            assert_eq!(
                packet.cast.unwrap().method,
                CastMethod::LinkedExileCounterCost
            );
            for _ in 0..30 {
                if g.state.announcing.is_none() {
                    break;
                }
                match g.state.pending {
                    Pending::PayCosts { .. } => {
                        if g.legal_actions().contains(&Action::BeginOrderedCosts) {
                            act(&mut g, Action::BeginOrderedCosts);
                        } else {
                            pay(&mut g);
                        }
                    }
                    Pending::CastCosts { .. } => {
                        let rows = &g
                            .state
                            .announcing
                            .as_ref()
                            .unwrap()
                            .cast_costs
                            .as_ref()
                            .unwrap()
                            .clauses;
                        let wanted = if counters_first {
                            CastCostClause::OriginCounters(3)
                        } else {
                            CastCostClause::Mana
                        };
                        let index = rows
                            .iter()
                            .position(|row| !row.paid && row.clause == wanted)
                            .or_else(|| rows.iter().position(|row| !row.paid))
                            .unwrap();
                        act(
                            &mut g,
                            Action::ChooseCastCost {
                                clause: index as u16,
                            },
                        );
                    }
                    Pending::AdditionalCost { .. } => {
                        let object = g.object_ref(source);
                        act(
                            &mut g,
                            Action::ChooseCreatureCounterCost {
                                object,
                                counter: CounterKind::Charge,
                            },
                        );
                    }
                    _ => panic!("selected face payment {:?}", g.state.pending),
                }
            }
            assert!(g.state.announcing.is_none());
            let receipt = g.state.stack.last().unwrap().cast.unwrap();
            assert_eq!(receipt.face, face);
            assert_eq!(receipt.payment, payment);
            assert_eq!(g.counter_count(source, CounterKind::Charge), 0);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            drain(&mut g);
            assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
            assert_eq!(g.state.objects[spell as usize].card, definition);
            assert_eq!(g.power(spell), if face == CastFace::Back { 8 } else { 1 });
            g.move_object(spell, Zone::Graveyard);
            assert_eq!(g.state.objects[spell as usize].card, physical);
        }
    }
}

#[test]
fn linked_counter_cast_rejects_transforming_backs_and_noncreature_alternatives() {
    let _scope = fixture_rules::activate(&[(card("Bear Cub"), &COUNTER_LINK)]);
    let mut g = scenario(Player::P0);
    let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
    g.add_counter(source, CounterKind::Charge, 3);
    for (name, face) in [
        (
            "Aang, Swift Savior // Aang and La, Ocean's Fury",
            CastFace::Back,
        ),
        (
            "Bilbo Baggins, Burglar // Take a Glance",
            CastFace::Adventure,
        ),
    ] {
        let spell = put(&mut g, Player::P0, name, Zone::Exile);
        link(&mut g, source, spell);
        assert!(
            g.legal_actions()
                .contains(&Action::AnnounceLinkedExileCounterCost {
                    card: spell,
                    source: g.object_ref(source),
                    face: CastFace::Normal,
                    flash_surcharge: false,
                })
        );
        let object = g.object_ref(source);
        reject(
            &mut g,
            Action::AnnounceLinkedExileCounterCost {
                card: spell,
                source: object,
                face,
                flash_surcharge: false,
            },
        );
    }
}

const ROLLBACK_COPY: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 17,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ROLLBACK_MANA: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            1, 0, 0, 0, 0, 0,
        ]))],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const ROLLBACK_TAX: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentNoncreatureSpellTax(2)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn foreign_aura_invalidating_linked_cast_restores_permission_and_offers_exact_mana_rollback() {
    for free in [false, true] {
        let _scope = fixture_rules::activate(&[
            (
                card("Bear Cub"),
                if free { &FREE_LINK } else { &COUNTER_LINK },
            ),
            (card("Grizzly Bears"), &ROLLBACK_COPY),
            (card("Llanowar Elves"), &ROLLBACK_MANA),
            (card("Short Bow"), &ROLLBACK_TAX),
        ]);
        let mut g = scenario(Player::P0);
        let source = put(&mut g, Player::P0, "Bear Cub", Zone::Battlefield);
        g.add_counter(source, CounterKind::Charge, 3);
        let mana = put(&mut g, Player::P0, "Llanowar Elves", Zone::Battlefield);
        let remaining_mana = put(&mut g, Player::P0, "Druid of the Cowl", Zone::Battlefield);
        let enchanted = put(&mut g, Player::P1, "Hill Giant", Zone::Battlefield);
        let blueprint = put(&mut g, Player::P1, "Witness Protection", Zone::Battlefield);
        g.state.objects[blueprint as usize].attached_to = Some(g.object_ref(enchanted));
        g.change_object_form(
            g.object_ref(blueprint),
            AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Unchanged,
                base: None,
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            },
            characteristic_layers::AnimationTypeMode::PreserveCardTypes,
        );
        let returning = put(&mut g, Player::P1, "Grizzly Bears", Zone::Exile);
        g.state.exile_links.push(ExileLink {
            ability_origin: None,
            source: g.object_ref(mana),
            exiled: g.object_ref(returning),
            return_zone: Zone::Battlefield,
        });
        let spell = put(
            &mut g,
            Player::P0,
            if free {
                "Pacifism"
            } else {
                "Druid of the Cowl"
            },
            Zone::Exile,
        );
        link(&mut g, source, spell);
        if free {
            put(&mut g, Player::P1, "Short Bow", Zone::Battlefield);
        }
        g.state.players[0].mana = [0; 6];
        let physical = g.object_ref(spell);
        let permission = g.state.linked_choices.as_ref().unwrap().links.clone();
        let action = if free {
            Action::AnnounceLinkedFree {
                card: spell,
                source: g.object_ref(source),
                face: CastFace::Normal,
                flash_surcharge: false,
            }
        } else {
            Action::AnnounceLinkedExileCounterCost {
                card: spell,
                source: g.object_ref(source),
                face: CastFace::Normal,
                flash_surcharge: false,
            }
        };
        act(&mut g, action);
        let checkpoint = g
            .state
            .cast_rollback
            .as_ref()
            .expect("linked proposals own the foreign-choice checkpoint");
        assert_eq!(checkpoint.spell, spell);
        assert_eq!(checkpoint.before.objects[spell as usize].zone, Zone::Exile);
        if free {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(source),
                },
            );
            if g.legal_actions().contains(&Action::FinishTargets) {
                act(&mut g, Action::FinishTargets);
            }
        }
        choose(
            &mut g,
            |a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == mana),
        );
        assert_eq!(g.actor(), Some(Player::P1));
        let object = Some(g.object_ref(blueprint));
        act(&mut g, Action::ChooseEntryCopy { object });
        let object = g.object_ref(remaining_mana);
        act(&mut g, Action::ChooseAuraAttachment { object });
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        assert_eq!(g.object_ref(spell), physical);
        assert!(matches!(g.state.pending, Pending::ManaRollback { .. }));
        let saved = g.snapshot();
        for keep in [false, true] {
            let mut raw = g.clone();
            let mut indexed = g.clone();
            let action = Action::ChooseManaRollback { keep };
            let index = indexed
                .legal_actions()
                .iter()
                .position(|a| *a == action)
                .unwrap();
            let actor = indexed.actor().unwrap();
            let revision = indexed.revision();
            act(&mut raw, action);
            indexed.apply_index(actor, revision, index).unwrap();
            assert_eq!(raw.snapshot(), indexed.snapshot());
            assert_eq!(
                raw.state.players[0].mana,
                if keep { [1, 0, 0, 0, 0, 0] } else { [0; 6] }
            );
            assert_eq!(
                raw.object_view(mana).zone,
                if keep {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(
                raw.object_view(returning).zone,
                if keep { Zone::Battlefield } else { Zone::Exile }
            );
            assert_eq!(raw.object_ref(spell), physical);
            assert_eq!(raw.object_view(spell).zone, Zone::Exile);
            assert_eq!(raw.counter_count(source, CounterKind::Charge), 3);
            let linked = raw.state.linked_choices.as_ref().unwrap();
            assert_eq!(linked.links, permission);
            assert!(linked.free_cast_uses.is_empty());
            assert!(linked.free_cast_approvals.is_empty());
            assert!(raw.state.announcing.is_none());
            assert!(raw.state.cast_rollback.is_none());
            if keep {
                assert_eq!(
                    raw.state.objects[returning as usize].card,
                    card("Witness Protection")
                );
                assert_eq!(
                    raw.temporary_copy_view(raw.object_ref(returning))
                        .unwrap()
                        .physical_card,
                    card("Grizzly Bears")
                );
                assert!(
                    !raw.legal_actions()
                        .iter()
                        .any(|a| matches!(a, Action::TapMana { card } if *card == remaining_mana))
                );
            }
            indexed.restore(&saved).unwrap();
            assert_eq!(indexed.snapshot(), saved);
        }
        assert_eq!(
            g.snapshot(),
            saved,
            "owned children do not change the pending parent"
        );
    }
}
