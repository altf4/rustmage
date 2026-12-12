use super::*;
#[test]
fn judgment_counters_free_the_judge_and_its_curse_makes_either_player_lose() {
    let p = Player::P1;
    let mut base = scenario(p);
    let judge = put(&mut base, p, "Faithbound Judge", Zone::Battlefield);
    for count in 0..=3 {
        let mut g = base.clone();
        g.add_counter(judge, CounterKind::Judgment, count);
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        assert_eq!(
            g.legal_actions().contains(&Action::Attack { card: judge }),
            count == 3
        );
        let mut g = base.clone();
        g.add_counter(judge, CounterKind::Judgment, count);
        g.begin_step(Step::Upkeep);
        g.give_priority();
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(
            g.counter_count(judge, CounterKind::Judgment),
            (count + 1).min(3)
        );
    }
    assert!(
        base.object_view(judge).keywords.contains(
            Keywords::DEFENDER
                .union(Keywords::FLYING)
                .union(Keywords::VIGILANCE)
        )
    );
    for player in [p, p.other()] {
        let mut g = base.clone();
        g.move_object(judge, Zone::Graveyard);
        cast_disturbed(&mut g, judge, Target::Player(player));
        assert_eq!(g.object_view(judge).name, "Sinner's Judgment");
        g.add_counter(judge, CounterKind::Judgment, 2);
        g.begin_step(Step::Upkeep);
        g.give_priority();
        g.prepare_triggers();
        let mut gone = g.clone();
        gone.move_object(judge, Zone::Graveyard);
        settle(&mut gone);
        assert_eq!(gone.object_view(judge).zone, Zone::Exile);
        assert_eq!(gone.outcome(), None);
        settle(&mut g);
        assert_eq!(g.outcome(), Some(Outcome::Winner(player.other())));
    }
}

#[test]
fn katilda_counts_spirit_enchantments_once_and_protects_its_bearer() {
    let p = Player::P0;
    let mut g = scenario(p);
    let katilda = put(&mut g, p, "Katilda, Dawnhart Martyr", Zone::Battlefield);
    let spirit = put(&mut g, p, "Dawnhart Geist", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Unholy Officiant", Zone::Battlefield);
    let ench = put(&mut g, p, "Sigarda's Summons", Zone::Battlefield);
    assert_eq!(stats(&g, katilda), (3, 3));
    assert!(
        g.object_view(katilda)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    let hit = |g: &mut Game, id| {
        g.apply_damage_batch(&[DamageEvent {
            source: g.damage_source(foreign),
            target: Target::Card(id),
            amount: 1,
            combat: false,
            preventable: true,
        }]);
        assert_eq!(g.object_view(id).damage, 0);
    };
    hit(&mut g, katilda);
    g.move_object(katilda, Zone::Graveyard);
    let host = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast_disturbed(&mut g, katilda, Target::Card(host));
    assert_eq!(stats(&g, host), (6, 6));
    let mut blanked = g.clone();
    let blank = put(&mut blanked, p, "Tamiyo's Compleation", Zone::Hand);
    cast(&mut blanked, blank, Some(Target::Card(host)));
    settle(&mut blanked);
    assert!(
        !blanked
            .object_view(host)
            .keywords
            .contains(Keywords::FLYING)
    );
    assert!(
        !rustmage_core::engine::ability_world::CharacteristicWorld::protected_from_subtype(
            &blanked,
            host,
            |subtype| subtype == "Vampire"
        )
    );
    // Compleation is a fourth controlled enchantment or Spirit.
    assert_eq!(stats(&blanked, host), (7, 7));
    hit(&mut g, host);
    assert!(
        g.object_view(host)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    g.move_object(ench, Zone::Hand);
    g.move_object(spirit, Zone::Hand);
    assert_eq!(stats(&g, host), (4, 4));
    g.move_object(katilda, Zone::Graveyard);
    assert_eq!(g.object_view(katilda).zone, Zone::Exile);
    assert_eq!(stats(&g, host), (3, 3));
}

#[test]
fn gutter_skulker_and_gutter_shortcut_prevent_blocks_for_only_one_attacker() {
    let p = Player::P1;
    for back in [false, true] {
        for together in [false, true] {
            let mut g = scenario(p);
            let spirit = put(
                &mut g,
                p,
                "Gutter Skulker",
                if back {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                },
            );
            let host = if back {
                let v = put(&mut g, p, "Hill Giant", Zone::Battlefield);
                cast_disturbed(&mut g, spirit, Target::Card(v));
                v
            } else {
                spirit
            };
            let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
            let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
            if together {
                begin_attack(&mut g, &[host, other]);
            } else {
                begin_attack(&mut g, &[host]);
            }
            assert_eq!(g.can_block_pair(blocker, host), together);
            if back {
                g.move_object(spirit, Zone::Graveyard);
                assert_eq!(g.object_view(spirit).zone, Zone::Exile);
                assert!(g.can_block_pair(blocker, host));
            }
        }
    }
}

#[test]
fn mirrorhall_copies_a_creature_and_ghastly_mimicry_creates_spirit_copies() {
    let p = Player::P0;
    let mut root = scenario(p);
    let bearer = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let source = put(&mut root, p, "Mirrorhall Mimic", Zone::Hand);
    cast(&mut root, source, None);
    act(&mut root, Action::Pass);
    act(&mut root, Action::Pass);
    let chosen = root.object_ref(bearer);
    act(
        &mut root,
        Action::ChooseEntryCopy {
            object: Some(chosen),
        },
    );
    settle(&mut root);
    assert_eq!(root.object_view(source).name, "Hill Giant");
    assert!(root.has_subtype(source, "Spirit"));
    root.move_object(source, Zone::Graveyard);
    cast_disturbed(&mut root, source, Target::Card(bearer));
    assert_eq!(root.object_view(source).name, "Ghastly Mimicry");
    root.begin_step(Step::Upkeep);
    root.give_priority();
    root.prepare_triggers();
    root.add_counter(bearer, CounterKind::PlusOne, 2);
    root.move_object(source, Zone::Graveyard);
    settle(&mut root);
    assert_eq!(root.object_view(source).zone, Zone::Exile);
    let id = root
        .state
        .objects
        .iter()
        .position(|o| o.is_token() && o.zone == Zone::Battlefield)
        .unwrap() as CardId;
    assert_eq!(root.object_view(id).name, "Hill Giant");
    assert_eq!(stats(&root, id), (3, 3));
    assert!(root.has_subtype(id, "Spirit") && root.has_subtype(id, "Giant"));
}
#[test]
fn the_egg_scries_and_returns_as_an_unblockable_serpent_after_sacrifice() {
    let front = Card::from_name("Biolume Egg").unwrap();
    let back = Card::from_name("Biolume Serpent").unwrap();
    for exile in [false, true] {
        let p = Player::P0;
        let mut g = scenario(p);
        if exile {
            put(&mut g, p.other(), "Leyline of the Void", Zone::Battlefield);
        }
        let egg = spawn(&mut g, p, front, Zone::Hand);
        cast(&mut g, egg, None);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.observe(p).library_choice.unwrap().remaining.len(), 2);
        for _ in 0..2 {
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::ArrangeLibrary {
                        destination: LibraryDestination::Top,
                        ..
                    }
                )
            });
        }
        settle(&mut g);
        assert!(g.object_view(egg).keywords.contains(Keywords::DEFENDER));
        g.record_control(g.object_ref(egg), p.other(), None);
        g.sacrifice_batch(&[(p.other(), egg)]);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(
            g.object_view(egg).zone,
            if exile { Zone::Exile } else { Zone::Graveyard }
        );
        let mut stale = g.clone();
        let destination = stale.object_view(egg).zone;
        stale.move_object(egg, Zone::Hand);
        stale.move_object(egg, destination);
        for branch in [&mut stale, &mut g] {
            branch.begin_step(Step::End);
            branch.give_priority();
            branch.prepare_triggers();
            settle(branch);
        }
        assert_eq!(stale.object_view(egg).zone, destination);
        let result = g.object_view(egg);
        assert_eq!(
            (result.zone, result.card, result.controller),
            (Zone::Battlefield, back, p)
        );
        reject(&mut g, activate(egg, 0));
        let first = put(&mut g, p, "Island", Zone::Battlefield);
        let second = put(&mut g, p, "Island", Zone::Battlefield);
        act(&mut g, activate(egg, 0));
        for id in [first, second] {
            let object = g.object_ref(id);
            act(&mut g, Action::ChooseAdditionalCost { object });
        }
        pay(&mut g);
        settle(&mut g);
        assert!(
            g.object_view(egg)
                .keywords
                .contains(Keywords::CANT_BE_BLOCKED)
        );
    }
}
