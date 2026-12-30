use crate::flows::{apply_raw_and_index, choose_targets};
use crate::support::*;
use rustmage::{PaidCastOrigin, PermanentType};
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn alternative(g: &Game, card: CardId, face: CastFace, cost: ManaCost) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

const REVEAL_HAND: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(1)]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SelfAlternativeRevealHand {
            mana: ManaCost::ZERO,
            excluded_kinds: LAND_KIND,
        }],
    }],
    ..CardRules::EMPTY
};

#[test]
fn reveal_hand_alternatives_share_one_scan_per_menu() {
    let definition = Card::from_name("Quick Study").unwrap();
    let _guard = fixture_rules::activate(&[(definition, &REVEAL_HAND)]);
    for width in [8, 96] {
        let mut game = scenario(P);
        game.state.players[0].mana = [0; 6];
        let mut offers = Vec::new();
        for _ in 0..width {
            let id = spawn(&mut game, P, definition, Zone::Hand);
            offers.push(alternative(&game, id, CastFace::Normal, ManaCost::ZERO));
            put(&mut game, Q, "Forest", Zone::Hand);
        }
        let land = put(&mut game, P, "Island", Zone::Hand);
        for blocked in [true, false] {
            if !blocked {
                game.move_object(land, Zone::Graveyard);
            }
            Game::take_hand_kind_rows();
            let menu = game.legal_actions();
            assert_eq!(
                Game::take_hand_kind_rows(),
                game.state.objects.len(),
                "expected one scan with {width} alternative costs, blocked={blocked}"
            );
            let found: Vec<_> = menu
                .into_iter()
                .filter(|a| matches!(a, Action::AnnouncePrintedManaAlternative { .. }))
                .collect();
            if blocked {
                assert!(found.is_empty());
            } else {
                assert_eq!(found, offers);
            }
        }
    }
}

#[test]
fn reveal_hand_alternative_waits_for_successful_payment() {
    let _guard =
        fixture_rules::activate(&[(Card::from_name("Quick Study").unwrap(), &REVEAL_HAND)]);
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Quick Study", Zone::Hand);
    let hand = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    put(&mut game, Q, "Island", Zone::Hand);
    let action = alternative(&game, spell, CastFace::Normal, ManaCost::ZERO);
    let mut blocked = game.clone();
    put(&mut blocked, P, "Forest", Zone::Hand);
    reject(&mut blocked, action.clone());
    cast(&mut blocked, spell, None);
    assert!(blocked.observe(Q).known_hand.is_empty());

    game.state.players[0].mana = [0; 6];
    apply_raw_and_index(&mut game, action);
    assert!(game.observe(Q).known_hand.is_empty());
    reject(&mut game, Action::PayCosts { payment: [1; 6] });
    assert!(game.observe(Q).known_hand.is_empty());
    apply_raw_and_index(&mut game, Action::PayCosts { payment: [0; 6] });
    assert!(game.observe(Q).known_hand.contains(&game.object_ref(hand)));
    settle(&mut game);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    assert_eq!(game.observe(Q).known_hand.len(), 1);
}

#[path = "../support/bestow.rs"]
mod bestow;
use bestow::{AURA, BESTOW_COST, CREATURE};

fn bestow_fixture() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Ivy Elemental").unwrap(), &CREATURE),
        (Card::from_name("Awakened Awareness").unwrap(), &AURA),
    ])
}

#[test]
fn bestow_checks_cast_permissions_against_the_aura() {
    let _guard = bestow_fixture();
    let mut g = scenario(P);
    let card = put(&mut g, P, "Ivy Elemental", Zone::Graveyard);
    let host = put(&mut g, P, "Leonardo, Sewer Samurai", Zone::Battlefield);
    let spell = g.object_ref(card);
    let announce = |origin| Action::AnnouncePrintedManaAlternative {
        object: spell,
        face: CastFace::Bestow,
        cost: BESTOW_COST,
        flash_surcharge: false,
        origin,
    };
    reject(&mut g, announce(PaidCastOrigin::GraveyardFinality));
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceGraveyardFinality { card, sneak: false })
    );
    let source = put(&mut g, P, "Muldrotha, the Gravetide", Zone::Battlefield);
    let permission = g.object_ref(source);
    let route = |permanent_type| {
        announce(PaidCastOrigin::GraveyardType {
            permission,
            permanent_type,
        })
    };
    reject(&mut g, route(PermanentType::Creature));
    apply_raw_and_index(&mut g, route(PermanentType::Enchantment));
    act(&mut g, Action::ChooseX { value: 1 });
    choose_targets(&mut g, &[Target::Card(host)]);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(host)));
    let second = put(&mut g, P, "Ivy Elemental", Zone::Graveyard);
    assert!(g.legal_actions().contains(&Action::PlayGraveyardPermanent {
        card: second,
        permission,
        permanent_type: PermanentType::Creature
    }));
    assert!(!g.legal_actions().iter().any(|a| matches!(
        a,
        Action::AnnouncePrintedManaAlternative {
            face: CastFace::Bestow,
            ..
        }
    )));
}

#[test]
fn bestow_prices_the_aura_and_keeps_x_on_both_resolution_paths() {
    let _guard = bestow_fixture();
    let mut game = scenario(P);
    let card = put(&mut game, P, "Ivy Elemental", Zone::Hand);
    let bestow = alternative(&game, card, CastFace::Bestow, BESTOW_COST);
    reject(&mut game, bestow.clone());
    let host = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.state.players[0].mana = [0, 2, 0, 0, 1, 0];
    reject(&mut game, bestow.clone());
    let payment = [0, 0, 0, 0, 2, 2];
    game.state.players[0].mana = payment;
    apply_raw_and_index(&mut game, bestow);
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    choose_targets(&mut game, &[Target::Card(host)]);
    apply_raw_and_index(&mut game, Action::PayCosts { payment });
    assert!(game.object_view(card).has_subtype("Aura"));
    assert_eq!(game.object_view(card).kinds & CREATURE_KIND, 0);

    let mut invalid = game.clone();
    invalid.move_object(host, Zone::Exile);
    invalid.move_object(host, Zone::Battlefield);
    settle(&mut invalid);
    assert_eq!(invalid.object_view(card).zone, Zone::Battlefield);
    assert_eq!(stats(&invalid, card), (2, 3));
    assert!(invalid.object_view(card).attached_to.is_none());

    settle(&mut game);
    assert_eq!(game.counter_count(card, CounterKind::PlusOne), 2);
    assert_eq!(
        game.object_view(card).attached_to,
        Some(game.object_ref(host))
    );
    assert!(!game.is_creature(card));
    assert!(game.object_view(card).has_subtype("Aura"));
    let same_object = game.object_ref(card);
    game.move_object(host, Zone::Graveyard);
    game.state_based_actions();
    assert_eq!(game.object_ref(card), same_object);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert!(!game.object_view(card).has_subtype("Aura"));
    assert!(game.is_creature(card));
    assert_eq!(stats(&game, card), (2, 3));
}
