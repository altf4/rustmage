//! Actual Dominaria spells, attachments, creature types, and payment interactions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn finish_targets(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn kicked(game: &mut Game, card: CardId, pay_kicker: bool) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: pay_kicker });
    pay(game);
    passes(game);
}

#[test]
fn cabal_paladin_recognizes_artifact_legendary_and_saga_casts() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Cabal Paladin", Zone::Battlefield);
    for (name, expected) in [
        ("Shock", 20),
        ("Swiftfoot Boots", 18),
        ("Yargle, Glutton of Urborg", 16),
        ("The Flame of Keld", 14),
    ] {
        let spell = put(&mut g, p, name, Zone::Hand);
        let target = (name == "Shock").then_some(Target::Player(p));
        cast(&mut g, spell, target);
        settle(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, expected);
    }
}

#[test]
fn caligo_forces_two_discards_only_on_a_kicked_entry() {
    for paid in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        let source = put(&mut g, p, "Caligo Skin-Witch", Zone::Hand);
        let discarded = [
            put(&mut g, p.other(), "Opt", Zone::Hand),
            put(&mut g, p.other(), "Shock", Zone::Hand),
        ];
        kicked(&mut g, source, paid);
        if paid {
            passes(&mut g);
            assert_eq!(g.actor(), Some(p.other()));
            for card in discarded {
                act(&mut g, Action::Discard { card });
            }
        }
        settle(&mut g);
        for card in discarded {
            assert_eq!(
                g.object_view(card).zone,
                if paid { Zone::Graveyard } else { Zone::Hand }
            );
        }
    }
}

#[test]
fn cast_down_and_fiery_intervention_offer_their_exact_target_scopes() {
    let p = Player::P0;
    let mut g = scenario(p);
    let legend = put(
        &mut g,
        p.other(),
        "Yargle, Glutton of Urborg",
        Zone::Battlefield,
    );
    let plain = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut g, p.other(), "Swiftfoot Boots", Zone::Battlefield);
    let spell = put(&mut g, p, "Cast Down", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(legend),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(plain),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(plain).zone, Zone::Graveyard);
    let intervention = put(&mut g, p, "Fiery Intervention", Zone::Hand);
    for (mode, target, illegal) in [(0, legend, artifact), (1, artifact, legend)] {
        let mut branch = g.clone();
        act(&mut branch, Action::AnnounceCast { card: intervention });
        act(&mut branch, Action::ChooseMode { mode });
        reject(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(illegal),
            },
        );
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        finish_targets(&mut branch);
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, Zone::Graveyard);
        assert_eq!(branch.object_view(illegal).zone, Zone::Battlefield);
    }
}

#[test]
fn dominaria_creature_auras_have_distinct_attachment_and_departure_effects() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let aura = put(&mut g, p, "Frenzied Rage", Zone::Hand);
    let vigor = put(&mut g, p, "Demonic Vigor", Zone::Hand);
    for spell in [aura, vigor] {
        cast(&mut g, spell, Some(Target::Card(body)));
        settle(&mut g);
    }
    assert_eq!(stats(&g, body), (5, 4));
    assert!(g.keywords(body).contains(Keywords::MENACE));
    g.move_object(aura, Zone::Exile);
    assert_eq!(stats(&g, body), (3, 3));
    assert!(!g.keywords(body).contains(Keywords::MENACE));
    let destroy = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, destroy, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_view(body).zone, Zone::Hand);
    assert_eq!(g.object_view(body).owner, p.other());
}

#[test]
fn divest_reveals_the_whole_hand_but_only_an_artifact_or_creature_is_selectable() {
    for name in ["Swiftfoot Boots", "Bear Cub"] {
        let p = Player::P0;
        let mut g = scenario(p);
        let land = put(&mut g, p.other(), "Island", Zone::Hand);
        let discard = put(&mut g, p.other(), name, Zone::Hand);
        let spell = put(&mut g, p, "Divest", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(p.other())));
        assert!(g.observe(p).known_hand.is_empty());
        passes(&mut g);
        let object = g.object_ref(land);
        assert!(g.observe(p).known_hand.contains(&object));
        reject(
            &mut g,
            Action::ChooseHandCard {
                object: Some(object),
            },
        );
        let object = g.object_ref(discard);
        act(
            &mut g,
            Action::ChooseHandCard {
                object: Some(object),
            },
        );
        assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
    }
}

#[test]
fn firefist_and_journeymage_count_controlled_wizards_with_different_thresholds() {
    let p = Player::P0;
    let mut g = scenario(p);
    let opponent_wizard = put(
        &mut g,
        p.other(),
        "Arcanis the Omnipotent",
        Zone::Battlefield,
    );
    let journeymage = put(&mut g, p, "Ghitu Journeymage", Zone::Hand);
    cast(&mut g, journeymage, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 20);
    let mut response = g.clone();
    let second = put(&mut response, p, "Ghitu Journeymage", Zone::Hand);
    let removal = put(&mut response, p, "Shock", Zone::Hand);
    cast(&mut response, second, None);
    passes(&mut response);
    assert_eq!(response.state.stack.len(), 1);
    cast(&mut response, removal, Some(Target::Card(journeymage)));
    settle(&mut response);
    assert_eq!(response.object_view(journeymage).zone, Zone::Graveyard);
    assert_eq!(response.state.players[p.other().index()].life, 20);

    let adept = put(&mut g, p, "Firefist Adept", Zone::Hand);
    cast(&mut g, adept, None);
    passes(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(journeymage),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(opponent_wizard),
        },
    );
    finish_targets(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(opponent_wizard).damage, 2);
    let another = put(&mut g, p, "Ghitu Journeymage", Zone::Hand);
    cast(&mut g, another, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
}

#[test]
fn ghitu_chronicler_and_keldon_overseer_apply_only_after_kicked_entries() {
    for paid in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        let instant = put(&mut g, p, "Opt", Zone::Graveyard);
        let foe_instant = put(&mut g, p.other(), "Shock", Zone::Graveyard);
        let body = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        g.state.objects[body as usize].tapped = true;
        let chronicler = put(&mut g, p, "Ghitu Chronicler", Zone::Hand);
        kicked(&mut g, chronicler, paid);
        if paid {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(foe_instant),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(instant),
                },
            );
            finish_targets(&mut g);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(instant).zone,
            if paid { Zone::Hand } else { Zone::Graveyard }
        );
        let overseer = put(&mut g, p, "Keldon Overseer", Zone::Hand);
        g.state.players[p.index()].mana = [8; 6];
        kicked(&mut g, overseer, paid);
        if paid {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(body),
                },
            );
            finish_targets(&mut g);
        }
        settle(&mut g);
        assert!(g.keywords(overseer).contains(Keywords::HASTE));
        assert_eq!(
            g.object_view(body).controller,
            if paid { p } else { p.other() }
        );
        assert_eq!(g.object_view(body).tapped, !paid);
        assert_eq!(g.keywords(body).contains(Keywords::HASTE), paid);
    }
}

#[test]
fn chainwhirler_damages_the_opponent_and_their_creatures_and_walkers() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "Nissa, Who Shakes the World",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let source = put(&mut g, p, "Goblin Chainwhirler", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert!(g.keywords(source).contains(Keywords::FIRST_STRIKE));
    assert_eq!(g.object_view(ally).damage, 0);
    assert_eq!(g.object_view(enemy).damage, 1);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 4);
    assert_eq!(g.state.players[p.other().index()].life, 19);
}

#[test]
fn warchief_reduces_goblin_spells_and_grants_haste_only_to_controlled_goblins() {
    let p = Player::P0;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Goblin Instigator", Zone::Battlefield);
    let source = put(&mut g, p, "Goblin Warchief", Zone::Battlefield);
    let goblin = put(&mut g, p, "Goblin Instigator", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut g, goblin, None);
    settle(&mut g);
    assert!(g.keywords(source).contains(Keywords::HASTE));
    assert!(g.keywords(goblin).contains(Keywords::HASTE));
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
    g.move_object(source, Zone::Exile);
    assert!(!g.keywords(goblin).contains(Keywords::HASTE));
}

#[test]
fn rat_colony_counts_other_controlled_rats_and_has_no_copy_limit() {
    let p = Player::P0;
    let card = Card::from_name("Rat Colony").unwrap();
    assert_eq!(card.info().deck_limit, None);
    let mut deck = vec![card; 7];
    deck.resize(60, Card::Forest);
    assert!(
        Game::new(Config {
            decks: [deck, vec![Card::Forest; 60]],
            seed: 7,
            starting_player: p,
            deck_rules: DeckRules::Constructed
        })
        .is_ok()
    );
    let mut g = scenario(p);
    let rat = put(&mut g, p, "Rat Colony", Zone::Battlefield);
    let other = put(&mut g, p, "Masked Vandal", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Rat Colony", Zone::Battlefield);
    assert_eq!(stats(&g, rat), (3, 1));
    assert_eq!(stats(&g, enemy), (2, 1));
    g.move_object(other, Zone::Exile);
    assert_eq!(stats(&g, rat), (2, 1));
}

#[test]
fn seismic_shift_destroys_the_land_and_applies_independent_block_restrictions() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Seismic Shift", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    for target in [first, second] {
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
    }
    finish_targets(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert!(g.keywords(first).contains(Keywords::CANT_BLOCK));
    assert!(g.keywords(second).contains(Keywords::CANT_BLOCK));
}

fn targeted_sacrifice(g: &mut Game, source: CardId, payment: CardId, target: Target) {
    act(
        g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(g, Action::ChooseTarget { target });
    finish_targets(g);
    let object = g.object_ref(payment);
    act(g, Action::ChooseAdditionalCost { object });
    pay(g);
    settle(g);
}

#[test]
fn orcish_vandal_and_siege_gang_commit_their_different_sacrifices() {
    let p = Player::P0;
    let mut g = scenario(p);
    let vandal = put(&mut g, p, "Orcish Vandal", Zone::Battlefield);
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    targeted_sacrifice(&mut g, vandal, artifact, Target::Player(p.other()));
    assert!(g.object_view(vandal).tapped);
    assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
    let commander = put(&mut g, p, "Siege-Gang Commander", Zone::Hand);
    cast(&mut g, commander, None);
    settle(&mut g);
    let goblins: Vec<_> = g.controlled_token_ids(p).collect();
    assert_eq!(goblins.len(), 3);
    assert!(goblins.iter().all(|&id| g.has_subtype(id, "Goblin")));
    targeted_sacrifice(&mut g, commander, commander, Target::Player(p.other()));
    assert_eq!(g.object_view(commander).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.other().index()].life, 16);
}

#[test]
fn soothsayer_can_sacrifice_itself_and_fury_always_draws() {
    let p = Player::P0;
    let mut g = scenario(p);
    let soothsayer = put(&mut g, p, "Thallid Soothsayer", Zone::Battlefield);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let fury = put(&mut g, p, "Warlord's Fury", Zone::Hand);
    cast(&mut g, fury, None);
    settle(&mut g);
    assert!(g.keywords(ally).contains(Keywords::FIRST_STRIKE));
    assert!(!g.keywords(enemy).contains(Keywords::FIRST_STRIKE));
    act(
        &mut g,
        Action::AnnounceActivate {
            card: soothsayer,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = g.object_ref(soothsayer);
    act(&mut g, Action::ChooseAdditionalCost { object });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(soothsayer).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}
