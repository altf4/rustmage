use super::*;

#[test]
fn crackling_emergence_protects_its_animated_land_after_a_real_destruction_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Mountain", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let aura = put(&mut g, p, "Crackling Emergence", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    super::spells_and_activations::choose_target(&mut g, Target::Card(own));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, own), (3, 3));
    assert!(g.is_creature(own) && g.keywords(own).contains(Keywords::HASTE));
    assert!(g.has_subtype(own, "Spirit") && g.has_subtype(own, "Mountain"));
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(own)));
    settle(&mut g);
    assert!(g.on_battlefield(own));
    assert!(!g.is_creature(own));
    assert!(g.keywords(own).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    g.finish_cleanup();
    assert!(!g.keywords(own).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn artifact_auras_follow_creature_type_and_grant_their_printed_effects() {
    let p = Player::P0;
    for (name, power, toughness, kw) in [
        ("Akki War Paint", 2, 1, Keywords::NONE),
        ("Clawing Torment", -1, -1, Keywords::CANT_BLOCK),
        ("Twisted Embrace", 1, 1, Keywords::NONE),
        ("Gift of Wrath", 2, 2, Keywords::MENACE),
    ] {
        let mut g = scenario(p);
        let vehicle = put(&mut g, p, "Brute Suit", Zone::Battlefield);
        let hostile = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let pilot = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut g, p, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: aura });
        if name == "Twisted Embrace" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(hostile),
                },
            );
        }
        super::spells_and_activations::choose_target(&mut g, Target::Card(vehicle));
        pay(&mut g);
        pair(&mut g);
        if name == "Twisted Embrace" {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(pilot),
                },
            );
            super::spells_and_activations::choose_target(&mut g, Target::Card(hostile));
            settle(&mut g);
            assert_eq!(g.object_view(hostile).zone, Zone::Graveyard);
        }
        assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(vehicle)));
        if kw != Keywords::NONE {
            assert!(!g.keywords(vehicle).contains(kw));
        }
        act(&mut g, activate(vehicle, 0));
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        let object = g.object_ref(pilot);
        act(&mut g, Action::ChooseCrewer { object });
        act(&mut g, Action::FinishCrew);
        settle(&mut g);
        assert_eq!(stats(&g, vehicle), (4 + power, 3 + toughness), "{name}");
        assert!(g.keywords(vehicle).contains(kw));
        g.finish_cleanup();
        assert!(!g.is_creature(vehicle));
        if kw != Keywords::NONE {
            assert!(!g.keywords(vehicle).contains(kw));
        }
        if name == "Clawing Torment" {
            g.change_controller(g.object_ref(vehicle), p.other());
            g.state.active = p.other();
            g.state.priority = p.other();
            g.begin_step(Step::Upkeep);
            g.prepare_triggers();
            settle(&mut g);
            assert_eq!(g.state.players[p.other().index()].life, 19);
            assert_eq!(g.state.players[p.index()].life, 20);
        }
        if name == "Gift of Wrath" {
            g.move_object(aura, Zone::Hand);
            g.prepare_triggers();
            settle(&mut g);
            let spirit = g
                .controlled_token_ids(p)
                .find(|id| g.has_subtype(*id, "Spirit"))
                .unwrap();
            assert_eq!(stats(&g, spirit), (2, 2));
            assert!(g.keywords(spirit).contains(Keywords::MENACE));
            assert_eq!(g.object_view(spirit).colors, 1 << ChoiceColor::Red.index());
        }
    }
}

#[test]
fn enormous_energy_blade_taps_the_creature_from_each_attachment_event() {
    let p = Player::P0;
    let mut g = scenario(p);
    let gear = put(&mut g, p, "Enormous Energy Blade", Zone::Battlefield);
    let first = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut g, activate(gear, 0));
    super::spells_and_activations::choose_target(&mut g, Target::Card(first));
    pay(&mut g);
    pair(&mut g);
    assert_eq!(stats(&g, first), (6, 2));
    assert!(!g.object_view(first).tapped);
    assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(second)));
    g.prepare_triggers();
    assert_eq!(stats(&g, first), (2, 2));
    assert_eq!(stats(&g, second), (7, 3));
    pair(&mut g);
    assert!(g.object_view(second).tapped);
    assert!(!g.object_view(first).tapped);
    settle(&mut g);
    assert!(g.object_view(first).tapped);
}
