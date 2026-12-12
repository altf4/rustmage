use super::*;

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn targeted_trigger(g: &mut Game, target: CardId) {
    let a = Action::ChooseTarget {
        target: Target::Card(target),
    };
    for _ in 0..12 {
        if g.legal_actions().contains(&a) {
            act(g, a);
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("missing trigger target");
}
#[test]
fn spirited_companion_and_mnemonic_sphere_draw_the_printed_numbers() {
    let p = Player::P1;
    for (name, zone, ability, count, dest) in [
        ("Spirited Companion", Zone::Hand, None, 1, Zone::Battlefield),
        ("Mnemonic Sphere", Zone::Hand, Some(1), 1, Zone::Graveyard),
        (
            "Mnemonic Sphere",
            Zone::Battlefield,
            Some(0),
            2,
            Zone::Graveyard,
        ),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, zone);
        if let Some(index) = ability {
            act(&mut g, activate(source, index));
            pay(&mut g);
        } else {
            cast(&mut g, source, None);
        }
        settle(&mut g);
        assert_eq!(g.object_view(source).zone, dest);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, count);
    }
}
#[test]
fn offering_control_blink_and_animation_distinguish_their_artifact_targets() {
    let p = Player::P0;
    for name in [
        "Lucky Offering",
        "Invoke the Winds",
        "Planar Incision",
        "Suit Up",
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        let host = put(&mut g, p.other(), "Dragonfly Suit", Zone::Battlefield);
        g.state.objects[host as usize].tapped = true;
        let original = g.object_ref(host);
        cast(&mut g, spell, Some(Target::Card(host)));
        settle(&mut g);
        match name {
            "Lucky Offering" => {
                assert_eq!(g.object_view(host).zone, Zone::Graveyard);
                assert_eq!(g.state.players[p.index()].life, 23);
            }
            "Invoke the Winds" => {
                assert_eq!(g.object_view(host).controller, p);
                assert!(!g.object_view(host).tapped);
            }
            "Planar Incision" => {
                assert_ne!(g.object_ref(host), original);
                assert_eq!(g.object_view(host).controller, p.other());
                assert!(!g.object_view(host).tapped);
                assert_eq!(g.counter_count(host, CounterKind::PlusOne), 1);
            }
            _ => {
                assert_eq!(stats(&g, host), (4, 5));
                assert_eq!(g.current_kinds(host) & 17, 17);
                assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
            }
        }
    }
}
#[test]
fn sky_blessed_samurai_affinity_counts_only_controlled_enchantments() {
    let p = Player::P1;
    let mut g = scenario(p);
    let samurai = put(&mut g, p, "Sky-Blessed Samurai", Zone::Hand);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 4];
    put(&mut g, p.other(), "Doubling Season", Zone::Battlefield);
    put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card: samurai });
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    cast(&mut g, samurai, None);
    settle(&mut g);
    assert_eq!(stats(&g, samurai), (4, 4));
    assert!(g.object_view(samurai).keywords.contains(Keywords::FLYING));
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}
#[test]
fn imperial_oath_makes_three_vigilant_samurai_before_scrying_three() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Imperial Oath", Zone::Hand);
    cast(&mut g, spell, None);
    pair(&mut g);
    let tokens: Vec<_> = g
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is_token())
        .map(|(i, _)| i as CardId)
        .collect();
    assert_eq!(tokens.len(), 3);
    for tok in tokens {
        assert_eq!(stats(&g, tok), (2, 2));
        assert!(g.has_subtype(tok, "Samurai"));
        assert!(g.object_view(tok).keywords.contains(Keywords::VIGILANCE));
    }
    assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 3);
    assert!(g.observe(p.other()).library_choice.is_none());
}
#[test]
fn seven_tail_mentor_buffs_a_friendly_vehicle_on_entry_and_death() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mentor = put(&mut g, p, "Seven-Tail Mentor", Zone::Hand);
    let vehicle = put(&mut g, p, "Dragonfly Suit", Zone::Battlefield);
    cast(&mut g, mentor, None);
    targeted_trigger(&mut g, vehicle);
    settle(&mut g);
    assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 1);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(mentor)));
    targeted_trigger(&mut g, vehicle);
    settle(&mut g);
    assert_eq!(g.counter_count(vehicle, CounterKind::PlusOne), 2);
}
#[test]
fn tapping_creatures_and_permanents_respects_cast_and_channel_origins() {
    let p = Player::P1;
    for name in ["Mothrider Patrol", "Network Disruptor", "Saiba Trespassers"] {
        let mut g = scenario(p);
        let first = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let second = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let origin = if name == "Mothrider Patrol" {
            Zone::Battlefield
        } else {
            Zone::Hand
        };
        let source = put(&mut g, p, name, origin);
        match name {
            "Network Disruptor" => {
                cast(&mut g, source, None);
                targeted_trigger(&mut g, first);
            }
            "Saiba Trespassers" => {
                act(&mut g, activate(source, 0));
                target_card(&mut g, first);
                target_card(&mut g, second);
                if g.legal_actions().contains(&Action::FinishTargets) {
                    act(&mut g, Action::FinishTargets);
                }
                pay(&mut g);
            }
            _ => {
                act(&mut g, activate(source, 0));
                target_card(&mut g, first);
                pay(&mut g);
            }
        }
        settle(&mut g);
        assert!(g.object_view(first).tapped);
        if name == "Saiba Trespassers" {
            assert_eq!(g.object_view(source).zone, Zone::Graveyard);
            assert!(g.object_view(second).tapped);
            g.state.active = p.other();
            g.begin_step(Step::Untap);
            assert!(g.object_view(first).tapped && g.object_view(second).tapped);
        }
        if name == "Mothrider Patrol" {
            assert!(g.object_view(source).tapped);
        }
    }
}
#[test]
fn sunblade_samurai_searches_only_for_basic_plains_and_gains_life_on_a_miss() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Sunblade Samurai", Zone::Hand);
    let plains = put(&mut g, p, "Plains", Zone::Library);
    let island = put(&mut g, p, "Island", Zone::Library);
    act(&mut g, activate(source, 0));
    pay(&mut g);
    pair(&mut g);
    assert!(g.observe(p.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: island });
    let mut miss = g.clone();
    act(&mut miss, Action::FinishSearch);
    assert_eq!(miss.state.players[p.index()].life, 22);
    act(&mut g, Action::ChooseSearch { card: plains });
    act(&mut g, Action::FinishSearch);
    assert_eq!(g.object_view(plains).zone, Zone::Hand);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life, 22);
}
#[test]
fn mirrorshell_crab_channels_against_an_opposing_spell_and_bills_its_controller() {
    let p = Player::P0;
    let mut g = scenario(p);
    let creature = put(&mut g, p, "Hill Giant", Zone::Hand);
    let crab = put(&mut g, p.other(), "Mirrorshell Crab", Zone::Hand);
    cast(&mut g, creature, None);
    act(&mut g, Action::Pass);
    act(&mut g, activate(crab, 0));
    choose(&mut g, |a| {
        matches!(
            a,
            Action::ChooseTarget {
                target: Target::Spell(_) | Target::Stack(_)
            }
        )
    });
    pay(&mut g);
    pair(&mut g);
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.observe(p).resolution_payment.unwrap().cost.generic, 3);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.object_view(crab).zone, Zone::Graveyard);
}
#[test]
fn skyswimmer_koi_can_decline_or_loot_on_an_artifact_entry() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Skyswimmer Koi", Zone::Battlefield);
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Hand);
    let top = put(&mut g, p, "Island", Zone::Library);
    cast(&mut g, artifact, None);
    pair(&mut g);
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.object_view(top).zone, Zone::Library);
    act(&mut g, Action::ChooseOptional { accept: true });
    if g.object_view(top).zone == Zone::Hand {
        choose(&mut g, |a| matches!(a, Action::Discard { .. }));
    }
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
}

#[test]
fn a_prohibited_optional_draw_does_not_force_a_discard_from_a_hacker_or_koi() {
    let p = Player::P0;
    for name in ["Moon-Circuit Hacker", "Skyswimmer Koi"] {
        let mut g = scenario(p);
        put(&mut g, p.other(), "Mornsong Aria", Zone::Battlefield);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let retained = put(&mut g, p, "Island", Zone::Hand);
        if name == "Moon-Circuit Hacker" {
            attack_through_damage(&mut g, source);
            assert_eq!(g.state.players[p.other().index()].life, 18);
        } else {
            let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Hand);
            cast(&mut g, artifact, None);
            pair(&mut g);
        }
        assert!(!g.state.stack.is_empty());
        pair(&mut g);
        assert_eq!(g.state.pending, Pending::Priority);
        reject(&mut g, Action::ChooseOptional { accept: true });
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(g.object_view(retained).zone, Zone::Hand);
    }
}
