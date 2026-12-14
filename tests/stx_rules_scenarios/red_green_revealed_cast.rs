//! Revealed cards retain library identity during casting and only the revealed remainder moves.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RevealTopLandOrCastFor(ManaCost {
            generic: 1,
            ..ManaCost::ZERO
        })],
    ),
    ..CardRules::EMPTY
};
const PREFIX: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RevealLibraryUntilMayCastFree(LibrarySelectionFilter::AllOf(&[
                LibrarySelectionFilter::Nonlegendary,
                LibrarySelectionFilter::ExcludingKinds(2),
                LibrarySelectionFilter::ManaValueAtMost(3),
            ])),
            Instruction::BottomLookedLibraryRandom,
        ],
    ),
    ..CardRules::EMPTY
};

fn resolve_reveal(g: &mut Game, card: CardId) {
    cast(g, card, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn cast_revealed(g: &Game, card: CardId) -> Action {
    Action::CastRevealedDuringResolution {
        object: g.object_ref(card),
        face: CastFace::Normal,
    }
}

#[test]
fn a_publicly_revealed_singleton_stays_known_and_a_shuffled_pair_loses_its_order() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &PREFIX)]);
    let p = Player::P0;
    for cards in [&["Forest"][..], &["Bear Cub"], &["Forest", "Island"]] {
        let mut game = scenario(p);
        while let Some(id) = game.top_library_card(p) {
            game.move_object(id, Zone::Hand);
        }
        let ids: Vec<_> = cards
            .iter()
            .map(|name| put(&mut game, p, name, Zone::Library))
            .collect();
        let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
        resolve_reveal(&mut game, spell);
        if cards == ["Bear Cub"] {
            assert!(game.legal_actions().contains(&cast_revealed(&game, ids[0])));
            act(&mut game, Action::FinishResolutionCasts);
        }
        settle(&mut game);
        let expected = (ids.len() == 1).then(|| game.object_ref(ids[0]));
        for viewer in [p, p.other()] {
            assert_eq!(
                game.observe(viewer).known_library_top[p.index()]
                    .as_ref()
                    .map(|v| v.object),
                expected.map(|top| if viewer == p {
                    top
                } else {
                    RevealedLibraryCard::FACE_ONLY
                })
            );
        }
        assert_eq!(game.state.players[p.index()].library.len(), ids.len());
        assert!(
            ids.iter()
                .all(|id| game.state.players[p.index()].library.contains(id))
        );
    }
}

#[test]
fn a_revealed_land_enters_after_the_land_play_while_a_nonland_can_stay_or_cost_one() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &TOP)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let played = put(&mut g, p, "Forest", Zone::Hand);
        act(&mut g, Action::PlayLand { card: played });
        assert!(g.state.land_played);
        let extra = put(&mut g, p, "Mountain", Zone::Library);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        resolve_reveal(&mut g, spell);
        assert_eq!(g.object_view(extra).zone, Zone::Battlefield);
        assert!(g.state.land_played);
        let card = put(&mut g, p, "Exsanguinate", Zone::Library);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        resolve_reveal(&mut g, spell);
        let object = g.object_ref(card);
        for viewer in [p, p.other()] {
            let obs = g.observe(viewer);
            let seen = obs.last_library_reveal.unwrap().revealed;
            assert_eq!(seen.card, g.object_view(card).card);
            assert_eq!(
                seen.object,
                if viewer == p {
                    object
                } else {
                    RevealedLibraryCard::FACE_ONLY
                }
            );
            assert_eq!(obs.resolution_free_casts.unwrap().remaining, vec![object]);
        }
        let mut decline = g.clone();
        act(&mut decline, Action::FinishResolutionCasts);
        settle(&mut decline);
        assert_eq!(decline.top_library_card(p), Some(card));
        assert_eq!(decline.object_view(card).zone, Zone::Library);
        g.state.players[p.index()].mana = [0; 6];
        // Both lands would otherwise fund the alternative cost.
        g.state.objects[played as usize].tapped = true;
        g.state.objects[extra as usize].tapped = true;
        let cast = cast_revealed(&g, card);
        reject(&mut g, cast.clone());
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        act(&mut g, cast);
        reject(&mut g, Action::ChooseX { value: 1 });
        pay(&mut g);
        let item = g.state.stack.last().unwrap();
        assert_eq!(item.x, Some(0));
        let cast = item.cast.unwrap();
        assert_eq!(
            (cast.origin, cast.method),
            (Zone::Library, CastMethod::ResolutionAlternative)
        );
        assert_eq!(cast.payment, [0, 0, 0, 0, 0, 1]);
        act(&mut g, Action::FinishResolutionCasts);
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.other().index()].life, 20);
    }
}

#[test]
fn the_first_qualifying_card_is_public_and_only_revealed_uncast_cards_are_randomly_bottomed() {
    let _scope = fixture_rules::activate(&[(Card::Divination, &PREFIX)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let untouched = game.state.players[p.index()].library.clone();
    let hit = put(&mut game, p, "Bear Cub", Zone::Library);
    let costly = put(&mut game, p, "Hill Giant", Zone::Library);
    let land = put(&mut game, p, "Island", Zone::Library);
    let legendary = put(&mut game, p, "Skrelv, Defector Mite", Zone::Library);
    let spell = spawn(&mut game, p, Card::Divination, Zone::Hand);
    resolve_reveal(&mut game, spell);
    let revealed = [legendary, land, costly, hit];
    for viewer in [p, p.other()] {
        let obs = game.observe(viewer);
        assert!(obs.library_cast_look.as_ref().unwrap().public);
        assert_eq!(
            obs.library_cast_look
                .unwrap()
                .cards
                .iter()
                .map(|o| o.id)
                .collect::<Vec<_>>(),
            revealed
        );
        assert_eq!(
            obs.resolution_free_casts.unwrap().remaining,
            vec![game.object_ref(hit)]
        );
    }
    for id in [legendary, land, costly, untouched[0]] {
        let wrong = cast_revealed(&game, id);
        reject(&mut game, wrong);
    }
    let checkpoint = game.snapshot();
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == Action::FinishResolutionCasts)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut indexed);
    settle(&mut game);
    assert_eq!(indexed.snapshot(), game.snapshot());
    let lib = &game.state.players[p.index()].library;
    assert_eq!(&lib[4..], untouched.as_slice());
    assert!(revealed.iter().all(|id| lib[..4].contains(id)));
    indexed.restore(&checkpoint).unwrap();
    let action = cast_revealed(&indexed, hit);
    act(&mut indexed, action);
    pay(&mut indexed);
    assert_eq!(
        indexed.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Free
    );
    act(&mut indexed, Action::FinishResolutionCasts);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(hit).zone, Zone::Battlefield);
    let lib = &indexed.state.players[p.index()].library;
    assert_eq!(&lib[3..], untouched.as_slice());
    assert!(
        [legendary, land, costly]
            .iter()
            .all(|id| lib[..3].contains(id))
    );
}
