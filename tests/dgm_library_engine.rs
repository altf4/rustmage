//! Shared hand-cast exchange and exact library prefix behavior.
use crate::{
    forks::{aim, branch},
    passes, pay_if_pending,
    support::*,
};
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
    rng::Rng,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;
const EXCHANGE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[Instruction::ExileCastSpellThenCastSharedType],
    )],
    ..CardRules::EMPTY
};
const OVERLOAD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[Instruction::damage(1)],
    ),
    extras: &CardExtras {
        overload: Some(&OverloadSpec {
            mana: ManaCost::with_symbols(1, &[ChoiceColor::Red]),
            program: &[Instruction::draw(2)],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const SPLIT: Card = Card::from_catalogue_id(16539); // Fire // Ice
const FUSE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(2)]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(16540),
            Card::from_catalogue_id(16541),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn empty_library(g: &mut Game, player: Player) {
    for id in g.state.players[player.index()].library.clone() {
        g.move_object(id, Zone::Exile);
    }
}
fn free(object: ObjectRef, face: CastFace) -> Action {
    Action::CastExiledDuringResolution { object, face }
}
fn bottom(g: &Game, before: Rng, mut cards: Vec<CardId>) {
    let mut rng = before;
    rng.shuffle(&mut cards);
    assert_eq!(g.state.rng, rng);
    assert_eq!(&g.state.players[P.index()].library[..cards.len()], cards);
    assert!(g.observe(P).cascade.is_none());
    assert!(g.observe(Q).resolution_free_casts.is_none());
}

#[test]
fn exchange_owns_only_its_exiles_and_randomly_bottoms_both_declined_and_unused_cards() {
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &EXCHANGE),
        (Card::Shock, &OVERLOAD),
        (SPLIT, &FUSE),
    ]);
    let mut g = scenario(P);
    let source = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, P, "Shock", Zone::Exile);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    let hidden = put(&mut g, P, "Shock", Zone::Library);
    let hit = spawn(&mut g, P, SPLIT, Zone::Library);
    let miss = put(&mut g, P, "Grizzly Bears", Zone::Library);
    let land = put(&mut g, P, "Forest", Zone::Library);
    let theirs = g.state.players[1].library.clone();
    act(
        &mut g,
        Action::AnnounceOverload {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    pay(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    let stacked = g.object_ref(spell);
    let seed = Rng(37);
    g.state.rng = seed;
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    assert_eq!(g.actor(), Some(P));
    assert!(g.state.stack.is_empty());
    assert_ne!(stacked, g.object_ref(spell));
    assert_eq!(g.state.rng, seed);
    let batch = [spell, land, miss, hit].map(|id| g.object_ref(id));
    for viewer in [P, Q] {
        let view = g.observe(viewer);
        let receipt = view.cascade.unwrap();
        assert_eq!(receipt.controller, P);
        assert_eq!(receipt.exiled, batch);
        assert_eq!(view.resolution_free_casts.unwrap().remaining, [batch[3]]);
        for arrival in batch {
            assert!(
                view.objects
                    .iter()
                    .any(|row| row.reference == arrival && row.zone == Zone::Exile)
            );
        }
        assert!(!view.objects.iter().any(|row| row.id == hidden));
    }
    let found = batch[3];
    reject(&mut g, free(stacked, CastFace::Normal));
    reject(&mut g, free(batch[0], CastFace::Normal));
    reject(&mut g, free(found, CastFace::Normal));
    reject(&mut g, free(found, CastFace::Fused));
    assert!(
        g.legal_actions()
            .contains(&free(found, CastFace::SplitLeft))
    );
    let mut decline = g.clone();
    branch(&mut decline, Action::FinishResolutionCasts);
    bottom(&decline, seed, vec![spell, land, miss, hit]);
    assert_eq!(decline.state.players[0].cards_drawn_this_turn, 0);
    let mut reexiled = g.clone();
    reexiled.move_object(miss, Zone::Exile);
    reexiled.move_object(hit, Zone::Exile);
    reject(&mut reexiled, free(found, CastFace::SplitRight));
    branch(&mut reexiled, Action::FinishResolutionCasts);
    bottom(&reexiled, seed, vec![spell, land]);
    branch(&mut g, free(found, CastFace::SplitRight));
    aim(&mut g, Target::Card(source));
    pay_if_pending(&mut g);
    assert_eq!(g.state.pending, Pending::Priority);
    assert_eq!(g.state.stack.len(), 1);
    let cast = g.state.stack[0].cast.unwrap();
    assert_eq!(
        (cast.origin, cast.method, cast.face, cast.payment),
        (Zone::Exile, CastMethod::Free, CastFace::SplitRight, [0; 6])
    );
    bottom(&g, seed, vec![spell, land, miss]);
    assert_eq!(g.state.players[1].library, theirs);
    assert_eq!(g.object_view(other).zone, Zone::Exile);
    assert_eq!(g.top_library_card(P), Some(hidden));
    settle(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(g.object_view(hidden).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn two_triggers_retain_the_cast_spell_type_without_exiling_a_new_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXCHANGE)]);
    let mut g = scenario(P);
    let ours = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let theirs = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    let second = put(&mut g, P, "Shock", Zone::Library);
    let first = put(&mut g, P, "Shock", Zone::Library);
    cast(&mut g, spell, Some(Target::Player(Q)));
    assert_eq!(g.state.stack.len(), 3);
    g.move_object(ours, Zone::Exile);
    g.move_object(theirs, Zone::Exile);
    let mut countered = g.clone();
    let cancel = put(&mut countered, Q, "Cancel", Zone::Hand);
    if countered.actor() != Some(Q) {
        act(&mut countered, Action::Pass);
    }
    cast(&mut countered, cancel, Some(Target::Spell(spell)));
    passes(&mut countered);
    assert_eq!(countered.object_view(spell).zone, Zone::Graveyard);
    for (mut world, original) in [(g, true), (countered, false)] {
        passes(&mut world);
        let exiles = world.observe(P).cascade.unwrap().exiled;
        assert_eq!(exiles.len(), if original { 2 } else { 1 });
        assert_eq!(exiles.last(), Some(&world.object_ref(first)));
        branch(&mut world, Action::FinishResolutionCasts);
        let saved = world.object_ref(spell);
        passes(&mut world);
        assert_eq!(
            world.observe(P).cascade.unwrap().exiled,
            [world.object_ref(second)]
        );
        branch(&mut world, Action::FinishResolutionCasts);
        assert_eq!(world.object_ref(spell), saved);
        assert_eq!(
            world.object_view(spell).zone,
            if original {
                Zone::Library
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(world.state.players[1].life, 20);
        assert!(world.state.stack.is_empty());
    }
}

#[test]
fn exchange_matches_the_cast_half_even_if_the_spell_was_countered() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXCHANGE)]);
    let mut g = scenario(P);
    let source = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Thrash // Threat", Zone::Hand);
    let sorcery = put(&mut g, P, "Divination", Zone::Library);
    let instant = put(&mut g, P, "Shock", Zone::Library);
    act(
        &mut g,
        Action::AnnounceSplit {
            card: spell,
            half: SplitHalf::Right,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if matches!(g.state.pending, Pending::SpellCost { .. }) {
        choose(&mut g, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    pay(&mut g);
    g.move_object(source, Zone::Exile);
    let mut countered = g.clone();
    let cancel = put(&mut countered, Q, "Cancel", Zone::Hand);
    if countered.actor() != Some(Q) {
        act(&mut countered, Action::Pass);
    }
    cast(&mut countered, cancel, Some(Target::Spell(spell)));
    passes(&mut countered);
    for mut world in [g, countered] {
        passes(&mut world);
        // The physical card is both instant and sorcery. Threat is a sorcery.
        assert_eq!(world.object_view(instant).zone, Zone::Exile);
        assert_eq!(
            world.observe(Q).resolution_free_casts.unwrap().remaining,
            [world.object_ref(sorcery)]
        );
        branch(&mut world, Action::FinishResolutionCasts);
        assert!(world.state.stack.is_empty());
    }
}

#[test]
fn empty_library_and_long_misses_bottom_the_original_without_a_cast_choice() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXCHANGE)]);
    for width in [0, 1, 32, 192] {
        let mut g = scenario(P);
        empty_library(&mut g, P);
        put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, P, "Shock", Zone::Hand);
        for _ in 0..width {
            put(&mut g, P, "Forest", Zone::Library);
        }
        let batch = std::iter::once(spell)
            .chain(g.state.players[0].library.iter().copied().rev())
            .collect();
        cast(&mut g, spell, Some(Target::Player(Q)));
        let before = g.state.rng;
        Game::take_library_bottom_slot_moves();
        settle(&mut g);
        let moves = Game::take_library_bottom_slot_moves();
        assert!(
            moves <= 4 * (width + 1),
            "{width} cards needed {moves} bottom slot moves"
        );
        bottom(&g, before, batch);
        assert_eq!(g.state.players[0].library.len(), width + 1);
        assert_eq!(g.state.players[1].life, 20);
    }
}

#[test]
fn a_prevented_prefix_move_stops_without_claiming_or_exposing_the_top_card() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXCHANGE)]);
    let mut g = scenario(P);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P, "Shock", Zone::Hand);
    let blocked = put(&mut g, P, "Think Twice", Zone::Library);
    let first = put(&mut g, P, "Forest", Zone::Library);
    cast(&mut g, spell, Some(Target::Player(Q)));
    let before = g.state.rng;
    let top = g.object_ref(blocked);
    act(&mut g, Action::Pass);
    with_prevented_zone_move(top, || branch(&mut g, Action::Pass));
    assert_eq!(g.top_library_card(P), Some(blocked));
    assert_eq!(g.object_ref(blocked), top);
    assert!(!g.observe(Q).objects.iter().any(|row| row.id == blocked));
    bottom(&g, before, vec![spell, first]);
}

#[test]
fn first_shared_type_stops_even_for_lands_or_an_unavailable_free_cast() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXCHANGE)]);
    for (spell, hit, blocker) in [
        ("Ornithopter", "Darksteel Citadel", None),
        ("Think Twice", "Village Rites", None),
        ("Think Twice", "Shock", Some("Drannith Magistrate")),
        ("Think Twice", "Shock", Some("Rule of Law")),
    ] {
        let mut g = scenario(P);
        put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        if let Some(name) = blocker {
            put(&mut g, Q, name, Zone::Battlefield);
        }
        let spell = put(&mut g, P, spell, Zone::Hand);
        let untouched = put(&mut g, P, "Ornithopter", Zone::Library);
        let hit = put(&mut g, P, hit, Zone::Library);
        cast(&mut g, spell, None);
        let before = g.state.rng;
        settle(&mut g);
        bottom(&g, before, vec![spell, hit]);
        assert_eq!(g.top_library_card(P), Some(untouched));
    }
}

#[test]
fn free_hit_pays_mandatory_costs_and_can_neither_overload_nor_choose_positive_x() {
    let x = Card::from_name("Finale of Revelation").unwrap();
    const X: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::ChosenX,
            )],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &EXCHANGE),
        (Card::Shock, &OVERLOAD),
        (x, &X),
    ]);
    for (original, hit_name) in [
        ("Think Twice", "Village Rites"),
        ("Think Twice", "Shock"),
        ("Divination", "Finale of Revelation"),
    ] {
        let mut g = scenario(P);
        let provider = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, P, original, Zone::Hand);
        let hit = put(&mut g, P, hit_name, Zone::Library);
        cast(&mut g, spell, None);
        passes(&mut g);
        reject(
            &mut g,
            Action::AnnounceOverload {
                card: hit,
                face: CastFace::Normal,
                flash_surcharge: false,
                origin: PaidCastOrigin::PaidResolution,
            },
        );
        let object = g.object_ref(hit);
        branch(&mut g, free(object, CastFace::Normal));
        reject(&mut g, Action::ChooseX { value: 1 });
        if hit_name == "Village Rites" {
            assert_eq!(g.state.pending, Pending::AdditionalCost { player: P });
            assert_eq!(g.object_view(spell).zone, Zone::Exile);
            assert!(g.observe(Q).additional_cost.is_none());
            let object = g.object_ref(provider);
            branch(&mut g, Action::ChooseAdditionalCost { object });
        } else if hit_name == "Shock" {
            aim(&mut g, Target::Player(Q));
        }
        pay_if_pending(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        let cast = g.state.stack[0].cast.unwrap();
        assert_eq!((cast.payment, cast.method), ([0; 6], CastMethod::Free));
        if hit_name == "Finale of Revelation" {
            assert_eq!(g.state.stack[0].x, Some(0));
        }
        assert_eq!(g.object_view(spell).zone, Zone::Library);
        settle(&mut g);
        assert_eq!(
            g.state.players[1].life,
            if hit_name == "Shock" { 19 } else { 20 }
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if hit_name == "Village Rites" { 2 } else { 0 }
        );
        if hit_name == "Village Rites" {
            assert_eq!(g.object_view(provider).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn miracle_uses_the_hand_trigger_and_the_exiled_spell_does_not_repeat_it() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EXCHANGE)]);
    let mut g = scenario(P);
    put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    put(&mut g, P, "Lorehold, the Historian", Zone::Battlefield);
    let hit = put(&mut g, P, "Shock", Zone::Library);
    let draw = put(&mut g, P, "Think Twice", Zone::Library);
    g.state.step = Step::Upkeep;
    passes(&mut g);
    assert!(g.observe(Q).miracle.is_none());
    branch(&mut g, Action::RevealMiracle);
    passes(&mut g);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    let object = g.object_ref(draw);
    branch(
        &mut g,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    pay_if_pending(&mut g);
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    let cast = g.state.stack[0].cast.unwrap();
    assert_eq!(
        (cast.origin, cast.method),
        (Zone::Hand, CastMethod::Miracle)
    );
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    let object = g.object_ref(hit);
    branch(&mut g, free(object, CastFace::Normal));
    aim(&mut g, Target::Player(Q));
    pay_if_pending(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.object_view(draw).zone, Zone::Library);
    assert_eq!(g.state.players[1].life, 18);
}
