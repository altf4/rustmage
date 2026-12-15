//! Private search, exact public exiles and voluntary free casts during resolution.
use super::choices_common::*;
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::SearchDifferentNamesWithoutShuffle(SearchSpec {
                filter: SearchFilter::ColorCount(ColorCount::Exactly(1)),
                maximum: 3,
                destination: SearchDestination::ExileAndRemember,
                tapped: false,
                reveal: false,
            }),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnRememberedExileToLibrary,
                players: PlayerSet::Opponent,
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
                amount: 1,
                optional_skip: None,
            },
            Instruction::ShuffleAfterSearches,
            Instruction::CastRememberedExilesFree,
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};

fn free(g: &Game, card: CardId) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(card),
        face: CastFace::Normal,
    }
}

fn finish_casts(g: &mut Game) {
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(g, Action::FinishResolutionCasts);
    }
}

#[test]
fn private_search_exiles_different_names_then_shuffles_once_after_opponent_picks() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    for count in 0..=3 {
        let p = if count % 2 == 0 {
            Player::P1
        } else {
            Player::P0
        };
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let found = ["Grizzly Bears", "Bear Cub", "Hill Giant"]
            .map(|name| put(&mut g, p, name, Zone::Library));
        let duplicate = put(&mut g, p, "Grizzly Bears", Zone::Library);
        let multicolor = put(&mut g, p, "Ruby, Daring Tracker", Zone::Library);
        let colorless = put(&mut g, p, "Gingerbrute", Zone::Library);
        let other = put(&mut g, p.other(), "Hill Giant", Zone::Library);
        let unrelated = put(&mut g, p, "Hill Giant", Zone::Exile);
        let stale = pick(&g, found[0]);
        cast(&mut g, spell, None);
        resolve(&mut g);
        for card in [colorless, multicolor, other, unrelated] {
            reject(&mut g, Action::ChooseSearch { card });
        }
        for &card in &found[..count] {
            act(&mut g, Action::ChooseSearch { card });
            let hidden = g.observe(p.other());
            assert!(hidden.search_choice.is_none());
            assert!(hidden.effect_choice.is_none());
            assert!(hidden.zone_reveals.is_empty());
            reject(&mut g, Action::ChooseSearch { card: duplicate });
        }
        let mut expected_rng = g.state.rng;
        let mut expected = g.state.players[p.index()].library.clone();
        expected.retain(|id| !found[..count].contains(id));
        branch(&mut g, Action::FinishSearch);
        if count > 0 {
            assert_eq!(g.actor(), Some(p.other()));
            assert_eq!(g.state.rng, expected_rng);
            assert_eq!(g.state.players[p.index()].library, expected);
            assert_eq!(g.object_view(spell).zone, Zone::Stack);
            for viewer in [p, p.other()] {
                let view = g.observe(viewer).effect_choice.unwrap();
                assert!(!view.optional);
                assert_eq!(
                    view.candidates,
                    found[..count]
                        .iter()
                        .map(|&id| g.object_ref(id))
                        .collect::<Vec<_>>()
                );
            }
            for &card in &found[..count] {
                assert_eq!(g.object_view(card).zone, Zone::Exile);
            }
            reject(&mut g, stale);
            let wrong = pick(&g, unrelated);
            reject(&mut g, wrong);
            reject(&mut g, Action::FinishEffectChoice);
            let choose = pick(&g, found[0]);
            branch(&mut g, choose);
            expected.push(found[0]);
        }
        expected_rng.shuffle(&mut expected);
        assert_eq!(g.state.rng, expected_rng);
        assert_eq!(g.state.players[p.index()].library, expected);
        if count > 1 {
            assert_eq!(g.actor(), Some(p));
            let remaining = g.observe(p).resolution_free_casts.unwrap().remaining;
            assert_eq!(
                remaining,
                found[1..count]
                    .iter()
                    .map(|&id| g.object_ref(id))
                    .collect::<Vec<_>>()
            );
            reject(&mut g, Action::Pass);
            let invalid = free(&g, found[0]);
            reject(&mut g, invalid);
            if count == 3 {
                for order in [[found[1], found[2]], [found[2], found[1]]] {
                    let mut child = g.clone();
                    for card in order {
                        let cast = free(&child, card);
                        branch(&mut child, cast);
                        pay(&mut child);
                        let item = child.state.stack.last().unwrap();
                        assert_eq!(item.source.unwrap().id, card);
                        assert_eq!(item.cast.unwrap().payment, [0; 6]);
                    }
                    finish_casts(&mut child);
                    assert_eq!(child.object_view(spell).zone, Zone::Exile);
                    assert_eq!(child.state.stack.len(), 2);
                    settle(&mut child);
                    for id in order {
                        assert_eq!(child.object_view(id).zone, Zone::Battlefield);
                    }
                }
            }
            branch(&mut g, Action::FinishResolutionCasts);
        }
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        assert_eq!(g.object_view(found[0]).zone, Zone::Library);
        for &id in found[..count].iter().skip(1) {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
    }
}

#[test]
fn free_spell_can_target_the_still_resolving_search_before_it_exiles_itself() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Divination", Zone::Hand);
    let answer = put(&mut g, p, "Negate", Zone::Library);
    let chosen = put(&mut g, p, "Grizzly Bears", Zone::Library);
    cast(&mut g, spell, None);
    resolve(&mut g);
    for card in [chosen, answer] {
        act(&mut g, Action::ChooseSearch { card });
    }
    act(&mut g, Action::FinishSearch);
    let action = pick(&g, chosen);
    act(&mut g, action);
    let cast = free(&g, answer);
    act(&mut g, cast);
    aim(&mut g, Target::Spell(spell));
    pay(&mut g);
    finish_casts(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.object_view(answer).zone, Zone::Stack);
    settle(&mut g);
    assert_eq!(g.object_view(answer).zone, Zone::Graveyard);
}

const CAST_TARGET: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: 3,
            },
            predicate: &TargetPredicate::WithoutKinds(1),
        }),
        program: &[Instruction::CastTargetedGraveyardFreeWithoutExile],
    }],
    ..CardRules::EMPTY
};
fn target_graveyard(g: &mut Game, p: Player) {
    let source = put(g, p, "Grizzly Bears", Zone::Hand);
    cast(g, source, None);
    resolve(g);
}

#[test]
fn free_graveyard_cast_has_a_required_target_but_an_optional_normal_destination_cast() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CAST_TARGET)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let spell = put(&mut g, p, "Divination", Zone::Graveyard);
    let expensive = put(&mut g, p, "Day of Judgment", Zone::Graveyard);
    let creature = put(&mut g, p, "Gingerbrute", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    target_graveyard(&mut g, p);
    for card in [expensive, creature, foreign] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    reject(&mut g, Action::FinishTargets);
    let mut uncastable = g.clone();
    aim(&mut uncastable, Target::Card(land));
    resolve(&mut uncastable);
    assert_eq!(
        uncastable.legal_actions(),
        [Action::Concede, Action::FinishResolutionCasts]
    );
    act(&mut uncastable, Action::FinishResolutionCasts);
    assert_eq!(uncastable.object_view(land).zone, Zone::Graveyard);
    aim(&mut g, Target::Card(spell));
    let mut stale = g.clone();
    stale.move_object(spell, Zone::Hand);
    stale.move_object(spell, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Zone::Graveyard);
    resolve(&mut g);
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(spell).zone, Zone::Graveyard);
    let action = free(&g, spell);
    branch(&mut g, action);
    pay(&mut g);
    finish_casts(&mut g);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.origin, receipt.method, receipt.payment),
        (Zone::Graveyard, CastMethod::Free, [0; 6])
    );
    assert!(!receipt.exile_on_graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn optional_free_graveyard_cast_still_requires_additional_costs() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &CAST_TARGET)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Demand Answers", Zone::Graveyard);
    target_graveyard(&mut g, p);
    aim(&mut g, Target::Card(spell));
    let mut blocked = g.clone();
    resolve(&mut blocked);
    let unavailable = free(&blocked, spell);
    reject(&mut blocked, unavailable);
    act(&mut blocked, Action::FinishResolutionCasts);
    let fuel = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let object = g.object_ref(fuel);
    resolve(&mut g);
    let cast = free(&g, spell);
    act(&mut g, cast);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }));
    }
    pay(&mut g);
    finish_casts(&mut g);
    assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}
