//! Private spell offers made while another spell or ability is resolving.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const LEGENDARY_OFFER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CastOwnedHandGraveyardExileFree(
            CastFilter::Legendary,
        )],
    ),
    ..CardRules::EMPTY
};
const HIDE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileControllerLibraryTopLinkedFaceDown(1)],
    ),
    ..CardRules::EMPTY
};
const FORETOLD: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 5,
            colored: [0; 6],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

fn spell_offer(game: &mut Game, source: CardId) {
    cast(game, source, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(matches!(
        game.state.pending,
        Pending::ResolutionCasts { .. }
    ));
}

fn proposed(game: &Game, id: CardId, face: CastFace) -> Action {
    let object = game.object_ref(id);
    match game.object_view(id).zone {
        Zone::Hand => Action::CastFreeDuringResolution { object, face },
        _ => Action::CastExiledDuringResolution { object, face },
    }
}

fn pay_child(game: &mut Game) {
    if game.state.announcing.is_some() {
        pay(game);
    }
}

#[test]
fn owned_legendary_offer_respects_exile_look_permission_ownership_and_proposed_spell_face() {
    let mite = Card::from_name("Skrelv, Defector Mite").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &LEGENDARY_OFFER),
        (Card::from_name("Opt").unwrap(), &HIDE),
        (mite, &FORETOLD),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let hidden = spawn(&mut game, p, mite, Zone::Library);
    let hide = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, hide, None);
    settle(&mut game);
    assert_eq!(game.object_view(hidden).zone, Zone::Exile);
    for viewer in [p, q] {
        assert!(game.observe(viewer).objects.iter().all(|o| o.id != hidden));
    }

    let foretell = spawn(&mut game, p, mite, Zone::Hand);
    let old_hand = game.object_ref(foretell);
    act(&mut game, Action::AnnounceForetell { object: old_hand });
    choose(&mut game, |a| matches!(a, Action::PayForetell { .. }));
    let foretold = game.object_ref(foretell);
    assert_ne!(old_hand, foretold);
    reject(
        &mut game,
        Action::AnnounceForetold {
            object: foretold,
            face: CastFace::Normal,
            flash_surcharge: false,
        },
    );
    let hand = put(
        &mut game,
        p,
        "Blex, Vexing Pest // Search for Blex",
        Zone::Hand,
    );
    let grave = put(
        &mut game,
        p,
        "Shaile, Dean of Radiance // Embrose, Dean of Shadow",
        Zone::Graveyard,
    );
    let public_exile = put(&mut game, p, "The Goose Mother", Zone::Exile);
    let nonlegend = put(&mut game, p, "Bear Cub", Zone::Exile);
    let foreign: Vec<_> = [Zone::Hand, Zone::Graveyard, Zone::Exile]
        .map(|zone| spawn(&mut game, q, mite, zone))
        .into();
    let source = put(&mut game, p, "Divination", Zone::Hand);
    spell_offer(&mut game, source);
    game.state.players[p.index()].mana = [0; 6];
    let own = game.observe(p).resolution_free_casts.unwrap();
    assert!(own.include_owned_viewable_exile);
    assert!(!own.remaining.contains(&game.object_ref(hidden)));
    assert!(own.remaining.contains(&foretold));
    assert!(game.observe(q).resolution_free_casts.is_none());
    assert!(
        game.observe(q)
            .objects
            .iter()
            .all(|o| o.id != foretell && o.id != hand)
    );
    for id in foreign.into_iter().chain([hidden, nonlegend]) {
        let action = proposed(&game, id, CastFace::Normal);
        reject(&mut game, action);
    }
    let wrong_face = proposed(&game, hand, CastFace::Back);
    reject(&mut game, wrong_face);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: old_hand,
            face: CastFace::Normal,
        },
    );
    let checkpoint = game.snapshot();
    for (id, face, origin) in [
        (hand, CastFace::Normal, Zone::Hand),
        (grave, CastFace::Back, Zone::Graveyard),
        (public_exile, CastFace::Normal, Zone::Exile),
        (foretell, CastFace::Normal, Zone::Exile),
    ] {
        let action = proposed(&game, id, face);
        let revision = game.revision();
        let at = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(p, revision, at).unwrap();
        act(&mut game, action);
        assert_eq!(game.snapshot(), indexed.snapshot());
        if id == public_exile {
            reject(&mut game, Action::ChooseX { value: 1 });
        }
        pay_child(&mut game);
        let child = game.state.stack.last().unwrap();
        let receipt = child.cast.unwrap();
        assert_eq!(
            (
                receipt.method,
                receipt.face,
                receipt.origin,
                receipt.payment
            ),
            (CastMethod::Free, face, origin, [0; 6])
        );
        assert_eq!(receipt.was_foretold, id == foretell);
        if id == public_exile {
            assert_eq!(child.x, Some(0));
        }
        assert!(game.observe(q).stack.iter().any(|s| s.id == child.id));
        assert!(
            game.legal_actions()
                .iter()
                .all(|a| matches!(a, Action::FinishResolutionCasts | Action::Concede))
        );
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
        assert_eq!(game.object_view(hidden).zone, Zone::Exile);
        game.restore(&checkpoint).unwrap();
    }
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.object_view(foretell).zone, Zone::Exile);
    assert!(game.observe(q).objects.iter().all(|o| o.id != foretell));
}

const TOP_FOUR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CastLibraryTopFree(4),
            Instruction::BottomLookedLibraryRandom,
        ],
    ),
    ..CardRules::EMPTY
};

fn finish_and_check_bottom(game: &mut Game, p: Player, remaining: &[CardId], untouched: &[CardId]) {
    // The offer is still open while its child is announced and committed.
    let mut bottom = remaining.to_vec();
    let mut rng = game.state.rng;
    rng.shuffle(&mut bottom);
    act(game, Action::FinishResolutionCasts);
    bottom.extend_from_slice(untouched);
    assert_eq!(
        &game.state.players[p.index()].library[..],
        bottom.as_slice()
    );
    assert_eq!(game.state.rng, rng);
    for viewer in [p, p.other()] {
        assert!(game.observe(viewer).library_cast_look.is_none());
    }
}

#[test]
fn four_private_library_cards_allow_one_free_spell_then_shuffle_only_the_actual_remainder() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TOP_FOUR)]);
    let p = Player::P0;
    for allow_discard in [false, true] {
        let mut game = scenario(p);
        let spare = allow_discard.then(|| put(&mut game, p, "Bear Cub", Zone::Hand));
        let fifth = put(&mut game, p, "Llanowar Elves", Zone::Library);
        let untouched = game.state.players[p.index()].library.clone();
        let dragon = put(&mut game, p, "Shivan Dragon", Zone::Library);
        let score = put(&mut game, p, "Big Score", Zone::Library);
        let mdfc = put(
            &mut game,
            p,
            "Shaile, Dean of Radiance // Embrose, Dean of Shadow",
            Zone::Library,
        );
        let land = put(&mut game, p, "Forest", Zone::Library);
        let source = put(&mut game, p, "Divination", Zone::Hand);
        spell_offer(&mut game, source);
        game.state.players[p.index()].mana = [0; 6];
        let top = [land, mdfc, score, dragon];
        let own = game.observe(p).library_cast_look.unwrap();
        assert!(!own.public);
        assert_eq!(own.cards.iter().map(|o| o.id).collect::<Vec<_>>(), top);
        let other = game.observe(p.other());
        assert!(other.library_cast_look.is_none() && other.resolution_free_casts.is_none());
        assert!(other.objects.iter().all(|o| !top.contains(&o.id)));
        for id in [fifth, land] {
            let invalid = proposed(&game, id, CastFace::Normal);
            reject(&mut game, invalid);
        }
        reject(&mut game, Action::PlayLand { card: land });
        assert!(
            game.legal_actions()
                .contains(&proposed(&game, dragon, CastFace::Normal))
        );
        let try_score = proposed(&game, score, CastFace::Normal);
        assert_eq!(game.legal_actions().contains(&try_score), allow_discard);
        let before = game.snapshot();
        let mut decline = game.clone();
        finish_and_check_bottom(&mut decline, p, &top, &untouched);
        let mut chosen = game.clone();
        let action = proposed(&game, mdfc, CastFace::Back);
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &action)
            .unwrap();
        let mut indexed = game.clone();
        act(&mut chosen, action);
        indexed.apply_index(p, revision, index).unwrap();
        assert_eq!(chosen.snapshot(), indexed.snapshot());
        pay_child(&mut chosen);
        let cast = chosen.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(
            (cast.method, cast.origin, cast.face, cast.payment),
            (CastMethod::Free, Zone::Library, CastFace::Back, [0; 6])
        );
        let wrong = proposed(&chosen, dragon, CastFace::Normal);
        reject(&mut chosen, wrong);
        finish_and_check_bottom(&mut chosen, p, &[land, score, dragon], &untouched);
        settle(&mut chosen);
        assert_eq!(chosen.object_view(mdfc).zone, Zone::Battlefield);
        indexed.restore(&before).unwrap();
        finish_and_check_bottom(&mut indexed, p, &top, &untouched);
        assert_eq!(indexed.snapshot(), decline.snapshot());
        if let Some(discard) = spare {
            let cost = game.object_ref(discard);
            act(&mut game, try_score);
            act(&mut game, Action::ChooseAdditionalCost { object: cost });
            pay_child(&mut game);
            assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
            finish_and_check_bottom(&mut game, p, &[land, mdfc, dragon], &untouched);
            settle(&mut game);
            assert_eq!(game.object_view(score).zone, Zone::Graveyard);
            assert_eq!(game.object_view(fifth).zone, Zone::Hand);
            assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
        } else {
            reject(&mut game, try_score);
        }
    }
}

#[test]
fn a_short_all_land_library_is_private_and_every_card_can_remain_uncast() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TOP_FOUR)]);
    let p = Player::P1;
    let mut game = scenario(p);
    while game.state.players[p.index()].library.len() > 2 {
        let id = game.top_library_card(p).unwrap();
        game.move_object(id, Zone::Hand);
    }
    let top: Vec<_> = game.state.players[p.index()]
        .library
        .iter()
        .rev()
        .copied()
        .collect();
    let spell = put(&mut game, p, "Divination", Zone::Hand);
    spell_offer(&mut game, spell);
    assert_eq!(game.observe(p).library_cast_look.unwrap().cards.len(), 2);
    assert!(game.observe(p.other()).library_cast_look.is_none());
    assert!(
        game.legal_actions()
            .iter()
            .all(|a| matches!(a, Action::FinishResolutionCasts | Action::Concede))
    );
    finish_and_check_bottom(&mut game, p, &top, &[]);
}
