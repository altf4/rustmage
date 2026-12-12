use super::*;

#[test]
fn disturbed_creatures_use_their_printed_cost_face_and_exile_replacement() {
    for (front, back, color, colored, generic, front_keywords, back_keywords, pt) in [
        (
            "Beloved Beggar",
            "Generous Soul",
            0,
            2,
            4,
            Keywords::NONE,
            Keywords::FLYING.union(Keywords::VIGILANCE),
            (4, 4),
        ),
        (
            "Mourning Patrol",
            "Morning Apparition",
            0,
            1,
            3,
            Keywords::VIGILANCE,
            Keywords::FLYING.union(Keywords::VIGILANCE),
            (2, 1),
        ),
        (
            "Baithook Angler",
            "Hook-Haunt Drifter",
            1,
            1,
            1,
            Keywords::NONE,
            Keywords::FLYING,
            (1, 2),
        ),
        (
            "Galedrifter",
            "Waildrifter",
            1,
            1,
            4,
            Keywords::FLYING,
            Keywords::FLYING,
            (2, 2),
        ),
        (
            "Chaplain of Alms",
            "Chapel Shieldgeist",
            0,
            1,
            3,
            Keywords::FIRST_STRIKE,
            Keywords::FLYING.union(Keywords::FIRST_STRIKE),
            (2, 1),
        ),
        (
            "Lunarch Veteran",
            "Luminous Phantom",
            0,
            1,
            1,
            Keywords::NONE,
            Keywords::FLYING,
            (1, 1),
        ),
        (
            "Covetous Castaway",
            "Ghostly Castigator",
            1,
            2,
            3,
            Keywords::NONE,
            Keywords::FLYING,
            (3, 4),
        ),
        (
            "Malevolent Hermit",
            "Benevolent Geist",
            1,
            1,
            2,
            Keywords::NONE,
            Keywords::FLYING,
            (2, 2),
        ),
        (
            "Overwhelmed Archivist",
            "Archive Haunt",
            1,
            1,
            3,
            Keywords::NONE,
            Keywords::FLYING,
            (2, 1),
        ),
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let id = put(&mut g, p, front, Zone::Graveyard);
        assert!(g.object_view(id).keywords.contains(front_keywords));
        let cost = &mut g.state.players[p.index()].mana;
        *cost = [0; 6];
        cost[color] = colored;
        cost[5] = generic - 1;
        reject(
            &mut g,
            Action::AnnounceDisturb {
                object: ObjectRef {
                    card: id,
                    generation: 0,
                },
                flash_surcharge: false,
            },
        );
        g.state.players[p.index()].mana[5] += 1;
        disturb(&mut g, id);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        let spell = g.state.stack.last().unwrap().clone();
        assert_eq!(spell.cast.unwrap().face, CastFace::Back);
        assert!(spell.targets.is_empty());
        let mut countered = g.clone();
        assert!(countered.counter_stack_item(spell.id, false));
        assert_eq!(countered.object_view(id).zone, Zone::Exile);
        resolve_top(&mut g);
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        if back == "Ghostly Castigator" {
            resolve_top(&mut g);
            act(&mut g, Action::ChooseOptional { accept: false });
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(id).card,
            Card::from_name(back).unwrap(),
            "{front}"
        );
        assert_eq!(stats(&g, id), pt);
        assert!(g.object_view(id).keywords.contains(back_keywords));
        let mut bounced = g.clone();
        bounced.move_object(id, Zone::Hand);
        assert_eq!(
            bounced.object_view(id).card,
            Card::from_name(front).unwrap()
        );
        g.move_object(id, Zone::Graveyard);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn chaplain_wards_itself_and_the_shieldgeist_wards_each_creature() {
    let p = Player::P0;
    for (back, other) in [(false, false), (true, false), (true, true)] {
        let mut g = scenario(p);
        let id = put(
            &mut g,
            p,
            "Chaplain of Alms",
            if back {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            },
        );
        if back {
            disturb(&mut g, id);
            settle(&mut g);
        }
        let victim = if other {
            put(&mut g, p, "Bear Cub", Zone::Battlefield)
        } else {
            id
        };
        let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
        act(&mut g, Action::Pass);
        cast(&mut g, shock, Some(Target::Card(victim)));
        resolve_top(&mut g);
        let mut paid = g.clone();
        choose(
            &mut paid,
            |a| matches!(a,Action::PayResolutionMana{payment} if payment.iter().sum::<u32>()==1),
        );
        settle(&mut paid);
        assert_ne!(paid.object_view(victim).zone, Zone::Battlefield);
        act(&mut g, Action::DeclineResolutionMana);
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Battlefield);
    }
}

#[test]
fn veteran_and_phantom_observe_opposite_zone_changes() {
    let p = Player::P0;
    let mut g = scenario(p);
    let vet = put(&mut g, p, "Lunarch Veteran", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    g.move_object(vet, Zone::Graveyard);
    disturb(&mut g, vet);
    settle(&mut g);
    g.move_object(bear, Zone::Exile);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    g.move_object(vet, Zone::Hand);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
}

#[test]
fn castaway_mills_then_castigator_shuffles_its_chosen_cards() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Covetous Castaway", Zone::Battlefield);
    let milled: Vec<_> = g.state.players[0]
        .library
        .iter()
        .rev()
        .take(3)
        .copied()
        .collect();
    g.move_object(id, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    for c in &milled {
        assert_eq!(g.object_view(*c).zone, Zone::Graveyard);
    }
    disturb(&mut g, id);
    resolve_top(&mut g);
    let targets = g.snapshot();
    for count in [0, 1, 3] {
        g.restore(&targets).unwrap();
        for &card in &milled[..count] {
            target_card(&mut g, card);
        }
        if count < 3 {
            act(&mut g, Action::FinishTargets);
        }
        resolve_top(&mut g);
        let decision = g.snapshot();
        for accept in [false, true] {
            g.restore(&decision).unwrap();
            let rng = g.state.rng;
            act(&mut g, Action::ChooseOptional { accept });
            settle(&mut g);
            assert_eq!(g.state.rng != rng, accept);
            for (index, &card) in milled.iter().enumerate() {
                let zone = if accept && index < count {
                    Zone::Library
                } else {
                    Zone::Graveyard
                };
                assert_eq!(g.object_view(card).zone, zone);
            }
        }
    }
}

#[test]
fn hermit_counters_noncreatures_and_its_reverse_face_protects_them() {
    let p = Player::P0;
    let mut g = scenario(p);
    let hermit = put(&mut g, p, "Malevolent Hermit", Zone::Battlefield);
    let other = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, other, Some(Target::Player(p)));
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    act(&mut g, activate(hermit, 0));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Spell(other),
        },
    );
    pay(&mut g);
    resolve_top(&mut g);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 20);
    assert_eq!(g.object_view(hermit).zone, Zone::Graveyard);
    disturb(&mut g, hermit);
    settle(&mut g);
    let mine = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, mine, Some(Target::Player(p.other())));
    assert!(!g.counter_stack_item(g.state.stack.last().unwrap().id, false));
    settle(&mut g);
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, bear, None);
    assert!(g.counter_stack_item(g.state.stack.last().unwrap().id, false));
}

#[test]
fn archivist_loots_on_entry_and_its_haunt_loots_on_attack() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Overwhelmed Archivist", Zone::Hand);
    let discard = put(&mut g, p, "Island", Zone::Hand);
    cast(&mut g, id, None);
    resolve_top(&mut g);
    resolve_top(&mut g);
    act(&mut g, Action::Discard { card: discard });
    assert_eq!(g.hand_count(p), 1);
    g.move_object(id, Zone::Graveyard);
    disturb(&mut g, id);
    settle(&mut g);
    g.state.objects[id as usize].summoning_sick = false;
    attack(&mut g, id);
    resolve_top(&mut g);
    choose(&mut g, |a| matches!(a, Action::Discard { .. }));
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}
