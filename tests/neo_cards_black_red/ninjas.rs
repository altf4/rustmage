use super::*;

#[test]
fn each_ninja_returns_the_unblocked_attacker_and_charges_its_own_cost() {
    for (name, generic, power) in [
        ("Biting-Palm Ninja", 2, 3),
        ("Dokuchi Shadow-Walker", 3, 5),
        ("Dokuchi Silencer", 1, 2),
        ("Mukotai Ambusher", 1, 3),
        ("Nashi, Moon Sage's Scion", 3, 3),
        ("Nezumi Prowler", 1, 3),
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let ninja = put(&mut g, p, name, Zone::Hand);
        let material = put(&mut g, p, "Hill Giant", Zone::Hand);
        let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let revealed = put(&mut g, p.other(), "Shock", Zone::Hand);
        let yours = put(&mut g, p, "Mountain", Zone::Library);
        let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Library);
        let start = activate(ninja, 0);
        reject(&mut g, start.clone());
        g.begin_step(Step::BeginCombat);
        pair(&mut g);
        act(&mut g, Action::Attack { card: attacker });
        act(&mut g, Action::FinishAttackers);
        pair(&mut g);
        act(&mut g, Action::FinishBlockers);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, generic];
        act(&mut g, start);
        assert!(
            g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(ninja))
        );
        let object = g.object_ref(attacker);
        act(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        pair(&mut g);
        assert_eq!(g.object_view(attacker).zone, Zone::Hand, "{name}");
        assert!(
            g.on_battlefield(ninja) && g.object_view(ninja).tapped,
            "{name}"
        );
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        if name == "Nezumi Prowler" {
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(ninja),
                },
            );
            settle(&mut g);
            assert!(g.keywords(ninja).contains(Keywords::DEATHTOUCH));
        }
        for _ in 0..6 {
            if g.state.players[p.other().index()].life < 20 {
                break;
            }
            act(&mut g, Action::Pass);
        }
        assert_eq!(
            g.state.players[p.other().index()].life,
            20 - power,
            "{name}"
        );
        if name == "Biting-Palm Ninja" {
            assert_eq!(g.counter_count(ninja, CounterKind::Menace), 1);
            pair(&mut g);
            act(&mut g, Action::ChooseOptional { accept: true });
            pair(&mut g);
            let object = g.object_ref(revealed);
            act(
                &mut g,
                Action::ChooseHandCard {
                    object: Some(object),
                },
            );
            assert_eq!(g.object_view(revealed).zone, Zone::Exile);
        } else if name == "Dokuchi Silencer" {
            pair(&mut g);
            act(&mut g, Action::Discard { card: material });
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(victim),
                },
            );
            settle(&mut g);
            assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        } else if name.starts_with("Nashi") {
            settle(&mut g);
            let grant = g.observe(p).paid_exile_allowances.remove(0);
            assert_eq!(grant.remaining, 1);
            assert!(grant.life_instead_of_mana);
            assert!(
                grant.objects.contains(&g.object_ref(yours))
                    && grant.objects.contains(&g.object_ref(theirs))
            );
        } else if name == "Nezumi Prowler" || name == "Mukotai Ambusher" {
            assert_eq!(g.state.players[p.index()].life, 23);
        }
    }
}
