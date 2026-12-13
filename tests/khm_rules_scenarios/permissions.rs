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
