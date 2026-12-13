use crate::{support::*, until};
use rustmage_core::{cards::*, engine::*};

fn activation(id: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card: id,
        ability,
        counter_payment: Counters::default(),
    }
}
fn snow(g: &mut Game, p: Player, n: usize) -> Vec<CardId> {
    (0..n)
        .map(|_| {
            let id = put(g, p, "Snow-Covered Island", Zone::Battlefield);
            act(g, Action::TapMana { card: id });
            id
        })
        .collect()
}
fn two_passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn finish_choice(g: &mut Game, action: Action) {
    if g.legal_actions().contains(&action) {
        act(g, action)
    }
}

#[test]
fn cold_activations_require_snow_and_pay_the_cost_on_the_printed_permanent() {
    for name in [
        "Frost Augur",
        "Frostpeak Yeti",
        "Icebind Pillar",
        "Pilfering Hawk",
    ] {
        let p = Player::P1;
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let victim = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
        let top = put(&mut g, p, "Graven Lore", Zone::Library);
        g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
        let use_it = activation(source, 0);
        reject(&mut g, use_it.clone());
        g.state.players[p.index()].mana = if name == "Frostpeak Yeti" {
            [0, 0, 0, 0, 0, 1]
        } else {
            [0; 6]
        };
        snow(&mut g, p, 1);
        act(&mut g, use_it);
        if name == "Icebind Pillar" {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(victim),
                },
            );
        }
        assert_eq!(g.mana_payment_domain().unwrap().snow.unwrap().required, 1);
        pay(&mut g);
        two_passes(&mut g);
        match name {
            "Frost Augur" => {
                assert_eq!(
                    g.observe(p).library_selection.as_ref().unwrap().remaining[0].id,
                    top
                );
                let other = g.observe(p.other());
                assert!(
                    other
                        .library_selection
                        .as_ref()
                        .is_none_or(|view| view.remaining.is_empty())
                );
                let mut decline = g.clone();
                act(&mut decline, Action::FinishLibrarySelection);
                assert_eq!(decline.object_view(top).zone, Zone::Library);
                act(&mut g, Action::SelectLibrary { card: top });
                finish_choice(&mut g, Action::FinishLibrarySelection);
                assert_eq!(g.object_view(top).zone, Zone::Hand);
                assert!(g.observe(p.other()).known_hand.contains(&g.object_ref(top)));
            }
            "Frostpeak Yeti" => {
                assert!(
                    g.object_view(source)
                        .keywords
                        .contains(Keywords::CANT_BE_BLOCKED)
                );
                until(&mut g, |g| {
                    g.state.active == p.other() && g.state.step == Step::Main1
                });
                assert!(
                    !g.object_view(source)
                        .keywords
                        .contains(Keywords::CANT_BE_BLOCKED)
                );
            }
            "Icebind Pillar" => {
                assert!(g.object_view(source).tapped && g.object_view(victim).tapped);
            }
            _ => {
                assert_eq!(g.object_view(top).zone, Zone::Hand);
                assert!(g.object_view(source).keywords.contains(Keywords::FLYING));
                act(&mut g, Action::Discard { card: top });
                assert_eq!(g.object_view(top).zone, Zone::Graveyard);
            }
        }
    }
}

#[test]
fn spirit_stages_check_the_live_subtype_and_its_final_grant_draws_only_for_player_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let spirit = put(&mut g, p, "Ascendant Spirit", Zone::Battlefield);
    for (slot, count) in [(1, 3), (0, 2), (1, 3), (2, 4), (2, 4)] {
        snow(&mut g, p, count);
        act(&mut g, activation(spirit, slot));
        pay(&mut g);
        settle(&mut g);
        let v = g.object_view(spirit);
        if slot == 1 && !v.has_subtype("Warrior") {
            assert_eq!(
                (v.power, v.toughness, v.counters.get(CounterKind::Flying)),
                (1, 1, 0)
            );
        }
        if slot == 0 {
            assert_eq!((v.power, v.toughness), (2, 3));
            assert!(v.has_subtype("Warrior") && v.has_subtype("Spirit"));
        }
        if slot == 1 && v.has_subtype("Warrior") {
            assert_eq!(
                (v.power, v.toughness, v.counters.get(CounterKind::Flying)),
                (4, 4, 1)
            );
            assert!(v.has_subtype("Angel"));
        }
    }
    assert_eq!(g.object_view(spirit).counters.plus_one, 4);
    until(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::Attack { card: spirit });
    act(&mut g, Action::FinishAttackers);
    until(&mut g, |g| {
        g.state.step == Step::Main2 && g.state.pending == Pending::Priority
    });
    assert_eq!(
        (
            g.state.players[p.index()].cards_drawn_this_turn,
            g.state.players[p.other().index()].life
        ),
        (2, 12)
    );
}

#[test]
fn avalanche_caller_animates_only_its_controllers_snow_land_and_the_form_expires() {
    let p = Player::P0;
    let mut g = scenario(p);
    let caller = put(&mut g, p, "Avalanche Caller", Zone::Battlefield);
    let ours = put(&mut g, p, "Snow-Covered Island", Zone::Battlefield);
    let ordinary = put(&mut g, p, "Island", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Snow-Covered Island", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, activation(caller, 0));
    for card in [ordinary, foreign] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    pay(&mut g);
    settle(&mut g);
    let land = g.object_view(ours);
    assert_eq!((land.kinds & 3, land.power, land.toughness), (3, 4, 4));
    assert!(
        land.has_subtype("Elemental")
            && land
                .keywords
                .contains(Keywords::HEXPROOF.union(Keywords::HASTE))
    );
    until(&mut g, |g| {
        g.state.active == p.other() && g.state.step == Step::Main1
    });
    assert_eq!(g.object_view(ours).kinds & 3, 2);
}

#[test]
fn strider_taps_either_way_and_only_a_cast_using_snow_skips_the_next_untap() {
    for snowy in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        let giant = put(&mut g, p, "Berg Strider", Zone::Hand);
        let target = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
        g.state.players[p.index()].mana = [0, u32::from(!snowy), 0, 0, 0, 4];
        if snowy {
            snow(&mut g, p, 1);
        }
        cast(&mut g, giant, None);
        two_passes(&mut g);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        settle(&mut g);
        assert!(g.object_view(target).tapped);
        until(&mut g, |g| {
            g.state.active == p.other() && g.state.step == Step::Main1
        });
        assert_eq!(g.object_view(target).tapped, snowy);
    }
}

#[test]
fn search_and_scry_measure_independently_paid_snow_units() {
    let p = Player::P1;
    let mut g = scenario(p);
    let find = put(&mut g, p, "Search for Glory", Zone::Hand);
    let land = put(&mut g, p, "Snow-Covered Island", Zone::Library);
    let reject_instant = put(&mut g, p, "Graven Lore", Zone::Library);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    snow(&mut g, p, 1);
    cast(&mut g, find, None);
    two_passes(&mut g);
    reject(
        &mut g,
        Action::ChooseSearch {
            card: reject_instant,
        },
    );
    act(&mut g, Action::ChooseSearch { card: land });
    finish_choice(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].life, 21);
    for n in [0usize, 2] {
        let mut g = scenario(p);
        let lore = put(&mut g, p, "Graven Lore", Zone::Hand);
        g.state.players[p.index()].mana = [0, 2 - n as u32, 0, 0, 0, 3];
        snow(&mut g, p, n);
        cast(&mut g, lore, None);
        two_passes(&mut g);
        if n > 0 {
            let choices = g.observe(p).library_choice.unwrap();
            assert_eq!(choices.remaining.len(), n);
            for card in choices.remaining {
                act(
                    &mut g,
                    Action::ArrangeLibrary {
                        card: card.id,
                        destination: LibraryDestination::Top,
                    },
                );
            }
        }
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    }
}

#[test]
fn kraken_reduces_its_own_spell_by_snow_lands_and_returns_exactly_three_as_a_cost() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.state.players[p.index()].mana = [0; 6];
    let kraken = put(&mut g, p, "Icebreaker Kraken", Zone::Hand);
    let lands = snow(&mut g, p, 3);
    let relic = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    g.state.objects[relic as usize].tapped = true;
    g.state.players[p.index()].mana[5] = 6;
    act(&mut g, Action::AnnounceCast { card: kraken });
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 3, 0, 0, 0, 6],
        },
    );
    two_passes(&mut g);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut g);
    act(&mut g, activation(kraken, 0));
    for id in lands {
        let reference = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object: reference });
    }
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(kraken).zone, Zone::Hand);
    until(&mut g, |g| {
        g.state.active == p.other() && g.state.step == Step::Main1
    });
    assert!(g.object_view(relic).tapped);
}

#[test]
fn the_harbinger_unit_can_fund_a_hand_foretell_or_an_instant_but_cannot_fund_a_creature_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Karfell Harbinger", Zone::Battlefield);
    let raven = put(&mut g, p, "Augury Raven", Zone::Hand);
    let sailor = put(&mut g, p, "Spectral Sailor", Zone::Hand);
    let opt = put(&mut g, p, "Opt", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(
        &mut g,
        Action::ActivateMana {
            card: source,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    reject(&mut g, Action::AnnounceCast { card: sailor });
    let mut instant = g.clone();
    cast(&mut instant, opt, None);
    assert_eq!(instant.object_view(opt).zone, Zone::Stack);
    let r = g.object_ref(raven);
    act(&mut g, Action::AnnounceForetell { object: r });
    act(
        &mut g,
        Action::PayForetell {
            payment: [0, 1, 0, 0, 0, 1],
        },
    );
    assert_eq!(g.object_view(raven).zone, Zone::Exile);
}

#[test]
fn blood_on_the_snow_chooses_the_destroyed_type_and_recovers_an_exact_post_sweep_card() {
    for mode in [0, 1] {
        let p = Player::P1;
        let mut g = scenario(p);
        let small = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let dead = put(&mut g, p, "Story Seeker", Zone::Graveyard);
        let large = put(&mut g, p, "Hill Giant", Zone::Graveyard);
        let walker = put(
            &mut g,
            p.other(),
            "Liliana, Dreadhorde General",
            Zone::Battlefield,
        );
        g.add_counter(walker, CounterKind::Loyalty, 6);
        let spell = put(&mut g, p, "Blood on the Snow", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 2];
        snow(&mut g, p, 2);
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseMode { mode });
        pay(&mut g);
        two_passes(&mut g);
        assert_eq!(
            g.object_view(walker).zone,
            if mode == 1 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            g.object_view(small).zone,
            if mode == 0 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        let too_big = g.object_ref(large);
        reject(&mut g, Action::SelectGraveyardReturn { object: too_big });
        let wanted = if mode == 0 { small } else { dead };
        let r = g.object_ref(wanted);
        act(&mut g, Action::SelectGraveyardReturn { object: r });
        settle(&mut g);
        assert_eq!(g.object_view(wanted).zone, Zone::Battlefield);
        assert!(!g.object_view(wanted).tapped);
    }
}
