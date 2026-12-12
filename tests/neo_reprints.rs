//! NEO reprints use their existing definitions across sets.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn mana(color: usize) -> Mana {
    let mut result = [0; 6];
    result[color] = 1;
    result
}

fn activate_mana(card: CardId, ability: u16, color: usize) -> Action {
    Action::ActivateMana {
        card,
        ability,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: mana(color),
    }
}

#[test]
fn fifteen_lands_have_their_printed_mana_and_the_entry_trigger_keeps_its_controller() {
    let p = Player::P1;
    for (name, colors) in [
        ("Plains", &[0][..]),
        ("Island", &[1][..]),
        ("Swamp", &[2][..]),
        ("Mountain", &[3][..]),
        ("Forest", &[4][..]),
        ("Bloodfell Caves", &[2, 3][..]),
        ("Blossoming Sands", &[4, 0][..]),
        ("Dismal Backwater", &[1, 2][..]),
        ("Jungle Hollow", &[2, 4][..]),
        ("Rugged Highlands", &[3, 4][..]),
        ("Scoured Barrens", &[0, 2][..]),
        ("Swiftwater Cliffs", &[1, 3][..]),
        ("Thornwood Falls", &[4, 1][..]),
        ("Tranquil Cove", &[0, 1][..]),
        ("Wind-Scarred Crag", &[3, 0][..]),
    ] {
        let mut g = scenario(p);
        let land = put(&mut g, p, name, Zone::Hand);
        g.state.players[p.index()].mana = [0; 6];
        act(&mut g, Action::PlayLand { card: land });
        if colors.len() == 1 {
            assert!(!g.object_view(land).tapped, "{name}");
            act(&mut g, Action::TapMana { card: land });
            assert_eq!(g.state.players[p.index()].mana, mana(colors[0]), "{name}");
            continue;
        }
        assert!(g.object_view(land).tapped, "{name}");
        assert_eq!(g.state.players[p.index()].life, 20);
        let mut transferred = g.clone();
        transferred.change_controller(transferred.object_ref(land), p.other());
        settle(&mut transferred);
        assert_eq!(transferred.state.players[p.index()].life, 21, "{name}");
        assert_eq!(transferred.state.players[p.other().index()].life, 20);
        settle(&mut g);
        reject(&mut g, activate_mana(land, 0, colors[0]));
        g.state.objects[land as usize].tapped = false;
        for color in 0..6 {
            let mut choice = g.clone();
            let action = activate_mana(land, 0, color);
            if colors.contains(&color) {
                act(&mut choice, action);
                assert_eq!(choice.state.players[p.index()].mana, mana(color), "{name}");
                assert!(choice.object_view(land).tapped);
            } else {
                reject(&mut choice, action);
            }
        }
    }
}

#[test]
fn uncharted_haven_uses_all_five_entry_choices_and_each_copy_tracks_its_own() {
    let p = Player::P1;
    for (i, color) in [
        ChoiceColor::White,
        ChoiceColor::Blue,
        ChoiceColor::Black,
        ChoiceColor::Red,
        ChoiceColor::Green,
    ]
    .into_iter()
    .enumerate()
    {
        let mut g = scenario(p);
        let haven = put(&mut g, p, "Uncharted Haven", Zone::Hand);
        g.state.players[p.index()].mana = [0; 6];
        act(&mut g, Action::PlayLand { card: haven });
        act(
            &mut g,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::Color(color),
            },
        );
        assert!(g.object_view(haven).tapped);
        reject(&mut g, activate_mana(haven, 0, i));
        let other = put(&mut g, p, "Uncharted Haven", Zone::Hand);
        let entry = g.entry_move(other, Zone::Battlefield, false);
        g.stage_entries(vec![entry], None);
        assert!(g.advance_entries());
        let second = if i == 0 {
            ChoiceColor::Blue
        } else {
            ChoiceColor::White
        };
        act(
            &mut g,
            Action::ChooseEntryValue {
                value: EntryChoiceValue::Color(second),
            },
        );
        for (id, selected, wrong) in [(haven, i, second.index()), (other, second.index(), i)] {
            g.state.objects[id as usize].tapped = false;
            reject(&mut g, activate_mana(id, 0, wrong));
            act(&mut g, activate_mana(id, 0, selected));
        }
        let mut expected = mana(i);
        expected[second.index()] += 1;
        assert_eq!(g.state.players[p.index()].mana, expected);
    }
}

#[test]
fn secluded_courtyard_pays_for_a_matching_channel_or_spell_and_rejects_a_vehicle() {
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Secluded Courtyard", Zone::Hand);
    act(&mut g, Action::PlayLand { card: land });
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Dog").unwrap()),
        },
    );
    let tanuki = put(&mut g, p, "Greater Tanuki", Zone::Hand);
    let companion = put(&mut g, p, "Spirited Companion", Zone::Hand);
    let vehicle = put(&mut g, p, "Brute Suit", Zone::Hand);
    let forest = put(&mut g, p, "Forest", Zone::Library);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];

    let mut colorless = g.clone();
    act(&mut colorless, activate_mana(land, 0, 5));
    cast(&mut colorless, vehicle, None);
    settle(&mut colorless);
    assert!(colorless.on_battlefield(vehicle));

    let mut white = g.clone();
    act(&mut white, activate_mana(land, 1, 0));
    cast(&mut white, companion, None);
    settle(&mut white);
    assert!(white.on_battlefield(companion));
    assert_eq!(white.state.players[p.index()].cards_drawn_this_turn, 1);

    act(&mut g, activate_mana(land, 1, 4));
    reject(&mut g, Action::AnnounceCast { card: vehicle });
    choose(
        &mut g,
        |a| matches!(a, Action::AnnounceActivate { card, .. } if *card == tanuki),
    );
    pay(&mut g);
    assert_eq!(g.object_view(tanuki).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    pass_pair(&mut g);
    act(&mut g, Action::ChooseSearch { card: forest });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert!(g.on_battlefield(forest));
    assert!(g.object_view(forest).tapped);
}

#[test]
fn spell_pierce_cannot_target_a_creature_and_a_noncreatures_controller_pays_two() {
    let p = Player::P1;
    for creature in [true, false] {
        let mut g = scenario(p);
        let victim = put(
            &mut g,
            p,
            if creature {
                "Grizzly Bears"
            } else {
                "Divination"
            },
            Zone::Hand,
        );
        let counter = put(&mut g, p.other(), "Spell Pierce", Zone::Hand);
        cast(&mut g, victim, None);
        act(&mut g, Action::Pass);
        if creature {
            reject(&mut g, Action::AnnounceCast { card: counter });
            continue;
        }
        cast(&mut g, counter, Some(Target::Spell(victim)));
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        pass_pair(&mut g);
        let mut paid = g.clone();
        act(
            &mut paid,
            Action::PayResolutionMana {
                payment: [0, 0, 0, 0, 0, 2],
            },
        );
        settle(&mut paid);
        assert_eq!(paid.state.players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(paid.state.players[p.index()].mana, [0; 6]);
        act(&mut g, Action::DeclineResolutionMana);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    }
}

#[test]
fn thirst_draws_before_the_artifact_choice_and_keeps_both_discard_routes_available() {
    let p = Player::P0;
    let mut g = scenario(p);
    let undrawn = put(&mut g, p, "Mountain", Zone::Library);
    let first = put(&mut g, p, "Island", Zone::Library);
    let second = put(&mut g, p, "Swamp", Zone::Library);
    let artifact = put(&mut g, p, "Virus Beetle", Zone::Library);
    let thirst = put(&mut g, p, "Thirst for Knowledge", Zone::Hand);
    cast(&mut g, thirst, None);
    pass_pair(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    for id in [first, second, artifact] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
        assert!(g.observe(p.other()).objects.iter().all(|o| o.id != id));
    }
    assert_eq!(g.object_view(undrawn).zone, Zone::Library);
    reject(&mut g, Action::Discard { card: first });
    let mut alternate = g.clone();
    act(&mut alternate, Action::Discard { card: artifact });
    settle(&mut alternate);
    assert_eq!(alternate.hand_count(p), 2);
    assert_eq!(alternate.object_view(artifact).zone, Zone::Graveyard);
    act(&mut g, Action::DeclineEffectPayment);
    act(&mut g, Action::Discard { card: second });
    act(&mut g, Action::Discard { card: first });
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.object_view(artifact).zone, Zone::Hand);
}

#[test]
fn virus_beetle_makes_only_its_opponent_choose_a_private_discard() {
    let p = Player::P0;
    let mut g = scenario(p);
    let beetle = put(&mut g, p, "Virus Beetle", Zone::Hand);
    let candidates = ["Forest", "Island"].map(|name| put(&mut g, p.other(), name, Zone::Hand));
    cast(&mut g, beetle, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    for id in candidates {
        assert!(g.observe(p).objects.iter().all(|o| o.id != id));
    }
    act(
        &mut g,
        Action::Discard {
            card: candidates[0],
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(candidates[0]).zone, Zone::Graveyard);
    assert_eq!(g.object_view(candidates[1]).zone, Zone::Hand);
    assert_eq!(stats(&g, beetle), (1, 1));
}

#[test]
fn kindled_furys_first_strike_kills_the_blocker_before_it_can_deal_damage() {
    let p = Player::P1;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let fury = put(&mut g, p, "Kindled Fury", Zone::Hand);
    g.begin_step(Step::BeginCombat);
    pass_pair(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    pass_pair(&mut g);
    act(&mut g, Action::Block { blocker, attacker });
    act(&mut g, Action::FinishBlockers);
    g.state.players[p.index()].mana = mana(3);
    cast(&mut g, fury, Some(Target::Card(attacker)));
    pass_pair(&mut g);
    assert_eq!(stats(&g, attacker), (3, 2));
    assert!(g.keywords(attacker).contains(Keywords::FIRST_STRIKE));
    pass_pair(&mut g);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
    assert!(g.on_battlefield(attacker));
    assert_eq!(g.object_view(attacker).damage, 0);
    g.finish_cleanup();
    assert_eq!(stats(&g, attacker), (2, 2));
    assert!(!g.keywords(attacker).contains(Keywords::FIRST_STRIKE));
}
