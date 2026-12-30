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

#[test]
fn land_grant() {
    let mut game = scenario(P);
    let grant = put(&mut game, P, "Land Grant", Zone::Hand);
    let forest = put(&mut game, P, "Breeding Pool", Zone::Library);
    let wrong = put(&mut game, P, "Island", Zone::Library);
    let reveal = alternative(&game, grant, CastFace::Normal, ManaCost::ZERO);
    game.state.players[0].mana = [0; 6];

    let mut empty = game.clone();
    act(&mut empty, reveal.clone());
    pay(&mut empty);
    assert!(empty.observe(Q).known_hand.is_empty());
    super::keywords::pass_pair(&mut empty);
    let rng = empty.state.rng;
    act(&mut empty, Action::FinishSearch);
    settle(&mut empty);
    assert_ne!(empty.state.rng, rng);
    assert_eq!(empty.object_view(forest).zone, Zone::Library);

    let secret = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let mut paid = game.clone();
    put(&mut paid, P, "Temple Garden", Zone::Hand);
    reject(&mut paid, reveal.clone());
    paid.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut paid, grant, None);
    assert!(paid.observe(Q).known_hand.is_empty());
    assert_eq!(paid.state.players[0].mana, [0; 6]);

    apply_raw_and_index(&mut game, reveal);
    assert!(game.observe(Q).known_hand.is_empty());
    apply_raw_and_index(&mut game, Action::PayCosts { payment: [0; 6] });
    assert_eq!(game.observe(Q).known_hand, [game.object_ref(secret)]);
    for g in [&mut game, &mut paid] {
        super::keywords::pass_pair(g);
        reject(g, Action::ChooseSearch { card: wrong });
        let rng = g.state.rng;
        apply_raw_and_index(g, Action::ChooseSearch { card: forest });
        if g.legal_actions().contains(&Action::FinishSearch) {
            act(g, Action::FinishSearch);
        }
        settle(g);
        assert_ne!(g.state.rng, rng);
        assert_eq!(g.object_view(grant).zone, Zone::Graveyard);
        assert_eq!(g.object_view(forest).zone, Zone::Hand);
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(forest)));
    }
    assert!(
        !paid
            .observe(Q)
            .known_hand
            .contains(&paid.object_ref(secret))
    );
}

#[test]
fn refurbished_familiar() {
    for (artifacts, generic) in [(0, 3), (2, 1), (4, 0)] {
        let mut game = scenario(P);
        let card = put(&mut game, P, "Refurbished Familiar", Zone::Hand);
        for _ in 0..artifacts {
            put(&mut game, P, "Bone Saw", Zone::Battlefield);
        }
        put(&mut game, Q, "Bone Saw", Zone::Battlefield);
        let first = put(&mut game, Q, "Forest", Zone::Hand);
        let second = put(&mut game, Q, "Mountain", Zone::Hand);
        // Affinity discounts only generic mana and counts only controlled artifacts.
        game.state.players[0].mana = if generic == 0 {
            [0, 0, 0, 0, 0, 4]
        } else {
            [0, 0, 1, 0, 0, generic - 1]
        };
        assert!(!game.legal_actions().iter().any(|a| matches!(a,
            Action::Cast {card: id, ..} | Action::AnnounceCast {card: id} if *id == card)));
        game.state.players[0].mana = [0, 0, 1, 0, 0, generic];
        cast(&mut game, card, None);
        assert_eq!(game.state.players[0].mana, [0; 6]);
        super::keywords::pass_pair(&mut game);
        assert_eq!(stats(&game, card), (2, 1));
        assert!(game.keywords(card).contains(Keywords::FLYING));

        // Check the hand at resolution, including a change after the trigger.
        let mut empty = game.clone();
        empty.move_object(first, Zone::Graveyard);
        empty.move_object(second, Zone::Graveyard);
        settle(&mut empty);
        assert_eq!(empty.state.players[0].cards_drawn_this_turn, 1);

        let mut protected = game.clone();
        let tamiyo = put(
            &mut protected,
            Q,
            "Tamiyo, Collector of Tales",
            Zone::Battlefield,
        );
        protected.add_counter(tamiyo, CounterKind::Loyalty, 5);
        settle(&mut protected);
        assert_eq!(protected.object_view(first).zone, Zone::Hand);
        assert_eq!(protected.object_view(second).zone, Zone::Hand);
        assert_eq!(protected.state.players[0].cards_drawn_this_turn, 1);

        super::keywords::pass_pair(&mut game);
        assert_eq!(game.actor(), Some(Q));
        apply_raw_and_index(&mut game, Action::Discard { card: second });
        settle(&mut game);
        assert_eq!(game.object_view(first).zone, Zone::Hand);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, 0);
    }
}

#[test]
fn nyxborn_hydra() {
    let printed = Card::from_name("Nyxborn Hydra").unwrap();
    let abilities = Keywords::REACH.union(Keywords::TRAMPLE);
    let mut game = scenario(P);
    let card = spawn(&mut game, P, printed, Zone::Hand);
    let bestow = alternative(&game, card, CastFace::Bestow, BESTOW_COST);
    reject(&mut game, bestow.clone());
    for x in [0, 3] {
        let mut ordinary = game.clone();
        ordinary.state.players[0].mana = [0, 0, 0, 0, 1, x];
        crate::flows::cast_x(&mut ordinary, card, x, &[]);
        settle(&mut ordinary);
        assert_eq!(stats(&ordinary, card), (i128::from(x), i128::from(x) + 1));
        assert!(ordinary.keywords(card).contains(abilities));
        assert!(ordinary.object_view(card).has_subtype("Hydra"));
    }

    let host = put(&mut game, Q, "Grizzly Bears", Zone::Battlefield);
    game.state.players[0].mana = [0, 0, 0, 0, 2, 2];
    apply_raw_and_index(&mut game, bestow);
    act(&mut game, Action::ChooseX { value: 2 });
    choose_targets(&mut game, &[Target::Card(host)]);
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 3);
    assert_eq!(game.state.players[0].mana, [0; 6]);
    let spell = game.object_view(card);
    assert_eq!(spell.name, printed.name());
    assert_eq!(spell.card.identity(), "@bestow/nyxborn-hydra");
    assert_eq!(spell.card.front_face(), printed);
    assert!(spell.has_subtype("Aura") && !spell.has_subtype("Hydra"));
    let mut countered = game.clone();
    let negate = put(&mut countered, Q, "Negate", Zone::Hand);
    let scatter = put(&mut countered, Q, "Essence Scatter", Zone::Hand);
    act(&mut countered, Action::Pass);
    reject(&mut countered, Action::AnnounceCast { card: scatter });
    cast(&mut countered, negate, Some(Target::Spell(card)));
    settle(&mut countered);
    assert_eq!(countered.object_view(card).zone, Zone::Graveyard);
    assert_eq!(countered.object_view(card).card, printed);

    let mut invalid = game.clone();
    invalid.move_object(host, Zone::Exile);
    settle(&mut invalid);
    assert_eq!(stats(&invalid, card), (2, 3));
    assert!(invalid.is_creature(card));

    settle(&mut game);
    assert!(!game.is_creature(card));
    assert_eq!(
        game.object_view(card).attached_to,
        Some(game.object_ref(host))
    );
    assert!(game.object_view(card).has_subtype("Aura"));
    assert!(game.keywords(host).contains(abilities));
    assert_eq!(stats(&game, host), (4, 4));
    game.add_counter(card, CounterKind::PlusOne, 1);
    assert_eq!(stats(&game, host), (5, 5));
    let aura = game.object_ref(card);
    game.move_object(host, Zone::Graveyard);
    game.state_based_actions();
    assert_eq!(game.object_ref(card), aura);
    assert!(game.is_creature(card));
    assert!(game.object_view(card).has_subtype("Hydra"));
    assert!(!game.object_view(card).has_subtype("Aura"));
    assert!(game.keywords(card).contains(abilities));
    assert_eq!(stats(&game, card), (3, 4));
}

#[test]
fn copied_bestow_spell_retains_x_and_detaches_as_a_token_creature() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::from_name("Shock").unwrap(), &COPY)]);
    let mut g = scenario(P);
    let host = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let hydra = put(&mut g, P, "Nyxborn Hydra", Zone::Hand);
    let copy = put(&mut g, P, "Shock", Zone::Hand);
    let bestow = alternative(&g, hydra, CastFace::Bestow, BESTOW_COST);
    act(&mut g, bestow);
    act(&mut g, Action::ChooseX { value: 2 });
    choose_targets(&mut g, &[Target::Card(host)]);
    pay(&mut g);
    cast(&mut g, copy, Some(Target::Spell(hydra)));
    super::keywords::pass_pair(&mut g);
    let duplicate = g.state.stack.last().unwrap();
    assert!(duplicate.is_copy);
    assert_eq!(duplicate.mana_value(), 3);
    let token = duplicate.source.unwrap().id;
    settle(&mut g);
    assert_eq!(stats(&g, host), (6, 6));
    let forms = [hydra, token].map(|id| g.object_ref(id));
    for aura in forms {
        let view = g.object_view(aura.card);
        assert_eq!(view.attached_to, Some(g.object_ref(host)));
        assert_eq!(view.counters.plus_one, 2);
    }
    g.move_object(host, Zone::Graveyard);
    g.state_based_actions();
    for aura in forms {
        let view = g.object_view(aura.card);
        assert_eq!(g.object_ref(aura.card), aura);
        assert_eq!(view.is_token(), aura.card == token);
        assert!(view.has_subtype("Hydra"));
        assert_eq!(stats(&g, aura.card), (2, 3));
    }
}
