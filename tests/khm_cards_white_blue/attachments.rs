use crate::{support::*, until};
use rustmage_core::{cards::*, engine::*};

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn equip(g: &mut Game, gear: CardId, host: CardId) {
    act(g, activate(gear));
    act(g, target(host));
    pay(g);
    settle(g);
    assert_eq!(g.object_view(gear).attached_to, Some(g.object_ref(host)));
}
fn offered(g: &Game, predicate: impl Fn(&Action) -> bool) -> bool {
    g.legal_actions().iter().any(predicate)
}

#[test]
fn an_ox_crews_with_toughness_until_bound_while_a_bound_mana_creature_can_still_produce_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ox = put(&mut g, p, "Giant Ox", Zone::Battlefield);
    let car = put(&mut g, p, "Mobile Homestead", Zone::Battlefield);
    let bound = put(&mut g, p, "Bound in Gold", Zone::Hand);
    assert_eq!(stats(&g, ox), (0, 6));
    let mut clear = g.clone();
    act(&mut clear, activate(car));
    let r = clear.object_ref(ox);
    act(&mut clear, Action::ChooseCrewer { object: r });
    act(&mut clear, Action::FinishCrew);
    settle(&mut clear);
    assert!(clear.object_view(car).is_creature());
    cast(&mut g, bound, Some(Target::Card(ox)));
    settle(&mut g);
    reject(&mut g, activate(car));
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let aura = put(&mut g, p, "Bound in Gold", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(elf)));
    settle(&mut g);
    act(&mut g, Action::TapMana { card: elf });
    until(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::Attack { card: ox });
}

#[test]
fn runes_draw_on_any_permanent_and_either_buff_the_creature_or_follow_the_equipment_wearer() {
    for (name, keyword) in [
        ("Rune of Flight", Keywords::FLYING),
        ("Rune of Sustenance", Keywords::LIFELINK),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let gear = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
        let rune = put(&mut g, p, name, Zone::Hand);
        for host in [bear, gear] {
            let mut branch = g.clone();
            cast(&mut branch, rune, Some(Target::Card(host)));
            settle(&mut branch);
            assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, 1);
            if host == gear {
                assert!(!branch.object_view(gear).keywords.contains(keyword));
                equip(&mut branch, gear, bear);
                assert!(branch.object_view(bear).keywords.contains(keyword));
                equip(&mut branch, gear, giant);
                assert!(!branch.object_view(bear).keywords.contains(keyword));
                assert!(branch.object_view(giant).keywords.contains(keyword));
            } else {
                assert!(branch.object_view(bear).keywords.contains(keyword));
            }
        }
    }
}

#[test]
fn champion_finds_a_rune_and_offers_just_that_subtype_for_one_generic_mana() {
    let p = Player::P0;
    for (library, name) in [(true, "Rune of Flight"), (false, "Rune of Sustenance")] {
        let mut g = scenario(p);
        let champion = put(&mut g, p, "Runeforge Champion", Zone::Hand);
        let rune = put(
            &mut g,
            p,
            name,
            if library {
                Zone::Library
            } else {
                Zone::Graveyard
            },
        );
        let wrong = put(&mut g, p, "Bound in Gold", Zone::Graveyard);
        cast(&mut g, champion, None);
        until(&mut g, |g| {
            offered(g, |a| matches!(a, Action::ChooseSearchZones { .. }))
        });
        act(
            &mut g,
            Action::ChooseSearchZones {
                library,
                graveyard: true,
            },
        );
        reject(&mut g, Action::ChooseSearch { card: wrong });
        act(&mut g, Action::ChooseSearch { card: rune });
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_eq!(g.object_view(rune).zone, Zone::Hand);
        assert!(
            g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(rune))
        );
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut g, Action::AnnounceCast { card: rune });
        choose(
            &mut g,
            |a| matches!(a,Action::AnnounceCastWithManaAlternative{provider,object,..} if provider.card==champion && object.card==rune),
        );
        act(&mut g, target(champion));
        pay(&mut g);
        settle(&mut g);
        assert_eq!(
            g.object_view(rune).attached_to,
            Some(g.object_ref(champion))
        );
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn the_chosen_type_anthem_discounts_and_aura_recovery_keep_their_separate_restrictions() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let courser = put(&mut g, p, "Starnheim Courser", Zone::Battlefield);
    let enchantment = put(&mut g, p, "Rally the Ranks", Zone::Hand);
    let pick = put(&mut g, p, "Goldvein Pick", Zone::Hand);
    let generic_creature = put(&mut g, p, "Story Seeker", Zone::Hand);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    reject(
        &mut g,
        Action::AnnounceCast {
            card: generic_creature,
        },
    );
    cast(&mut g, enchantment, None);
    until(&mut g, |g| {
        offered(g, |a| matches!(a, Action::ChooseEntryValue { .. }))
    });
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    settle(&mut g);
    assert_eq!(
        (stats(&g, bear), stats(&g, other), stats(&g, courser)),
        ((3, 3), (2, 2), (2, 2))
    );
    assert!(g.object_view(courser).keywords.contains(Keywords::FLYING));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    cast(&mut g, pick, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);

    let mut g = scenario(p);
    let steel = put(&mut g, p, "Spectral Steel", Zone::Hand);
    let wearer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let destroy = put(&mut g, p, "Invoke the Divine", Zone::Hand);
    cast(&mut g, steel, Some(Target::Card(wearer)));
    settle(&mut g);
    assert_eq!(stats(&g, wearer), (4, 4));
    cast(&mut g, destroy, Some(Target::Card(steel)));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
    assert_eq!(stats(&g, wearer), (2, 2));
    let wrong = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Rune of Flight", Zone::Graveyard);
    let equipment = put(&mut g, p, "Goldvein Pick", Zone::Graveyard);
    let aura = put(&mut g, p, "Rune of Sustenance", Zone::Graveyard);
    act(&mut g, activate(steel));
    for card in [wrong, foreign, steel] {
        reject(&mut g, target(card));
    }
    for card in [aura, equipment] {
        let mut branch = g.clone();
        act(&mut branch, target(card));
        pay(&mut branch);
        assert_eq!(branch.object_view(steel).zone, Zone::Exile);
        settle(&mut branch);
        assert_eq!(branch.object_view(card).zone, Zone::Hand);
    }
}

#[test]
fn each_entry_equipment_can_decline_or_pay_for_its_own_attached_token_and_then_reequip() {
    for (name, token_name, power, toughness, cost) in [
        ("Valkyrie's Sword", "@token/khm-angel-warrior", 6, 5, 3),
        ("Giant's Amulet", "@token/khm-giant-wizard", 4, 5, 2),
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let gear = put(&mut g, p, name, Zone::Hand);
        let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
        cast(&mut g, gear, None);
        until(&mut g, |g| {
            offered(g, |a| matches!(a, Action::DeclineResolutionMana))
        });
        let mut decline = g.clone();
        act(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert!(decline.object_view(gear).attached_to.is_none());
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        settle(&mut g);
        let host = g.object_view(gear).attached_to.unwrap().card;
        assert_eq!(g.object_view(host).card.identity(), token_name);
        assert_eq!(stats(&g, host), (power, toughness));
        assert!(g.object_view(host).keywords.contains(if cost == 2 {
            Keywords::HEXPROOF
        } else {
            Keywords::VIGILANCE.union(Keywords::FLYING)
        }));
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, cost];
        equip(&mut g, gear, elf);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        if cost == 2 {
            assert!(g.object_view(elf).keywords.contains(Keywords::HEXPROOF));
            act(&mut g, Action::TapMana { card: elf });
            assert!(!g.object_view(elf).keywords.contains(Keywords::HEXPROOF));
        } else {
            assert_eq!(stats(&g, elf), (3, 2));
        }
    }
}

#[test]
fn bind_uses_its_hosts_power_for_damage_and_mists_can_be_cast_on_an_uncrewed_vehicle() {
    let p = Player::P1;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let bind = put(&mut g, p, "Bind the Monster", Zone::Hand);
    cast(&mut g, bind, Some(Target::Card(enemy)));
    settle(&mut g);
    assert!(g.object_view(enemy).tapped);
    assert_eq!(g.state.players[p.index()].life, 17);
    let car = put(&mut g, p.other(), "Mobile Homestead", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let mist = put(&mut g, p, "Mists of Littjara", Zone::Hand);
    until(&mut g, |g| {
        g.state.active == p.other()
            && g.state.step == Step::Main1
            && g.state.pending == Pending::Priority
    });
    assert!(g.object_view(enemy).tapped);
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut g, mist, Some(Target::Card(car)));
    settle(&mut g);
    assert_eq!(g.object_view(mist).attached_to, Some(g.object_ref(car)));
    if g.actor() != Some(p.other()) {
        act(&mut g, Action::Pass);
    }
    act(&mut g, activate(car));
    let r = g.object_ref(bear);
    act(&mut g, Action::ChooseCrewer { object: r });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert_eq!(stats(&g, car), (0, 3));
}

#[test]
fn valor_gives_its_controller_a_spirit_only_when_its_own_host_leaves() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let host = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let forest = put(&mut game, q, "Forest", Zone::Battlefield);
    let aura = put(&mut game, p, "Valor of the Worthy", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aura });
    reject(&mut game, target(forest));
    act(&mut game, target(host));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(host))
    );
    assert_eq!(stats(&game, host), (3, 3));

    for (spell, target, destination, creates_spirit) in [
        ("Disenchant", aura, Zone::Graveyard, false),
        ("Murder", other, Zone::Graveyard, false),
        ("Murder", host, Zone::Graveyard, true),
        ("Unsummon", host, Zone::Hand, true),
    ] {
        let mut branch = game.clone();
        let removal = put(&mut branch, p, spell, Zone::Hand);
        cast(&mut branch, removal, Some(Target::Card(target)));
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, destination);
        let view = branch.observe(q);
        let spirits: Vec<_> = view
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .collect();
        assert_eq!(spirits.len(), usize::from(creates_spirit));
        if let Some(spirit) = spirits.first() {
            assert!(spirit.has_subtype("Spirit") && spirit.keywords.contains(Keywords::FLYING));
            assert_eq!(
                (
                    spirit.controller,
                    spirit.colors,
                    spirit.power,
                    spirit.toughness
                ),
                (p, 1, 1, 1)
            );
            assert_eq!(branch.object_view(aura).zone, Zone::Graveyard);
        } else if target == aura {
            assert_eq!(stats(&branch, host), (2, 2));
        }
    }
}
