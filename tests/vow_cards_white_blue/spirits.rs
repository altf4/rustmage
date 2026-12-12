use super::*;
#[test]
fn disturb_pays_each_printed_cost_and_applies_the_exact_aura() {
    let p = Player::P0;
    for (name, back, paid, printed, base, bonus, stamp) in [
        (
            "Drogskol Infantry",
            "Drogskol Armaments",
            [1, 0, 0, 0, 0, 3],
            (2, 2),
            Keywords::NONE,
            (2, 2),
            Keywords::NONE,
        ),
        (
            "Kindly Ancestor",
            "Ancestor's Embrace",
            [1, 0, 0, 0, 0, 1],
            (2, 3),
            Keywords::LIFELINK,
            (0, 0),
            Keywords::LIFELINK,
        ),
        (
            "Twinblade Geist",
            "Twinblade Invocation",
            [1, 0, 0, 0, 0, 2],
            (1, 1),
            Keywords::DOUBLE_STRIKE,
            (0, 0),
            Keywords::DOUBLE_STRIKE,
        ),
        (
            "Binding Geist",
            "Spectral Binding",
            [0, 1, 0, 0, 0, 1],
            (3, 1),
            Keywords::NONE,
            (-2, 0),
            Keywords::NONE,
        ),
        (
            "Lantern Bearer",
            "Lanterns' Lift",
            [0, 1, 0, 0, 0, 2],
            (1, 1),
            Keywords::FLYING,
            (1, 1),
            Keywords::FLYING,
        ),
    ] {
        let mut g = scenario(p);
        let id = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, id, None);
        settle(&mut g);
        assert_eq!(stats(&g, id), printed);
        assert!(g.object_view(id).keywords.contains(base));
        let host = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        if name == "Binding Geist" {
            let mut attack = g.clone();
            attack.state.objects[id as usize].summoning_sick = false;
            begin_attack(&mut attack, &[id]);
            choose_trigger_target(&mut attack, Target::Card(host));
            settle(&mut attack);
            assert_eq!(stats(&attack, host), (1, 3));
        }
        g.move_object(id, Zone::Graveyard);
        let object = g.object_ref(id);
        let announce = Action::AnnounceDisturb {
            object,
            flash_surcharge: false,
        };
        let mut short = paid;
        short[5] -= 1;
        g.state.players[p.index()].mana = short;
        reject(&mut g, announce.clone());
        g.state.players[p.index()].mana = paid;
        act(&mut g, announce);
        target_card(&mut g, host);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(id).card, Card::from_name(back).unwrap());
        assert_eq!(g.object_view(id).attached_to, Some(g.object_ref(host)));
        assert_eq!(stats(&g, host), (3 + bonus.0, 3 + bonus.1));
        assert!(g.object_view(host).keywords.contains(stamp));
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        g.move_object(id, Zone::Graveyard);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
        assert_eq!(stats(&g, host), (3, 3));
    }
}
#[test]
fn attack_and_damage_abilities_belong_to_the_enchanted_creature() {
    let p = Player::P1;
    for (name, back) in [
        ("Distracting Geist", "Clever Distraction"),
        ("Mischievous Catgeist", "Catlike Curiosity"),
    ] {
        for attached in [false, true] {
            let mut g = scenario(p);
            let aura = put(
                &mut g,
                p,
                name,
                if attached {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                },
            );
            let attacker = if attached {
                let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
                cast_disturbed(&mut g, aura, Target::Card(bear));
                assert_eq!(g.object_view(aura).card, Card::from_name(back).unwrap());
                bear
            } else {
                aura
            };
            let owner = g.object_view(attacker).controller;
            g.state.active = owner;
            g.state.priority = owner;
            let victim = put(&mut g, owner.other(), "Hill Giant", Zone::Battlefield);
            if name == "Distracting Geist" {
                begin_attack(&mut g, &[attacker]);
                choose_trigger_target(&mut g, Target::Card(victim));
                settle(&mut g);
                assert!(g.object_view(victim).tapped);
            } else {
                let counts = g.state.players.clone().map(|pl| pl.cards_drawn_this_turn);
                g.apply_damage_batch(&[DamageEvent {
                    source: g.damage_source(attacker),
                    target: Target::Player(owner.other()),
                    amount: 1,
                    combat: true,
                    preventable: true,
                }]);
                g.prepare_triggers();
                settle(&mut g);
                assert_eq!(
                    g.state.players[owner.index()].cards_drawn_this_turn,
                    counts[owner.index()] + 1
                );
                assert_eq!(
                    g.state.players[owner.other().index()].cards_drawn_this_turn,
                    counts[owner.other().index()]
                );
            }
            if attached {
                g.move_object(aura, Zone::Graveyard);
                assert_eq!(g.object_view(aura).zone, Zone::Exile);
            }
        }
    }
}
