use super::*;

#[test]
fn bonders_allow_both_uniform_and_split_payment_for_their_hybrid_symbols() {
    for (name, colors, generic) in [
        ("Alert Heedbonder", [4, 0], 1),
        ("Cunning Nightbonder", [1, 2], 0),
        ("Jubilant Skybonder", [0, 1], 1),
        ("Proud Wildbonder", [3, 4], 2),
        ("Sonorous Howlbonder", [2, 3], 1),
    ] {
        check_hybrid(name, colors, 2, generic);
    }
}

#[test]
fn heedbonder_counts_vigilant_creatures_at_resolution_including_itself() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Alert Heedbonder", Zone::Hand);
    cast_hybrid(&mut g, source, [1, 0, 0, 0, 1, 0], 1);
    settle(&mut g);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    put(&mut g, Q, "Alert Heedbonder", Zone::Battlefield);
    g.begin_step(Step::End);
    g.prepare_triggers();
    assert_eq!(g.state.stack.len(), 1);
    g.add_counter(ally, CounterKind::Vigilance, 1);
    let mut removed = g.clone();
    removed.move_object(source, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(removed.state.players[0].life, 21);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn nightbonder_flashes_in_and_its_protection_can_be_lost_before_a_counterspell_resolves() {
    let mut g = scenario(Q);
    let provider = put(&mut g, P, "Cunning Nightbonder", Zone::Hand);
    act(&mut g, Action::Pass);
    cast_hybrid(&mut g, provider, [0, 1, 1, 0, 0, 0], 0);
    settle(&mut g);
    let spell = put(&mut g, P, "Adaptive Shimmerer", Zone::Hand);
    let counter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
    if g.actor() == Some(Q) {
        act(&mut g, Action::Pass);
    }
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[0].mana[5] = 4;
    cast(&mut g, spell, None);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(!g.stack_item_is_counterable(&g.state.stack[0]));
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(spell)));
    let mut removed = g.clone();
    removed.move_object(provider, Zone::Graveyard);
    settle(&mut removed);
    assert_eq!(removed.object_view(spell).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, spell), (3, 3));
    assert!(g.on_battlefield(spell));

    let mut own = scenario(P);
    put(&mut own, P, "Cunning Nightbonder", Zone::Battlefield);
    let sorcery = put(&mut own, P, "Divination", Zone::Hand);
    own.state.players[0].mana = [0, 1, 0, 0, 0, 1];
    reject(&mut own, Action::AnnounceCast { card: sorcery });
    own.state.players[0].mana[5] = 2;
    cast(&mut own, sorcery, None);
    assert!(own.stack_item_is_counterable(&own.state.stack[0]));
}

#[test]
fn skybonder_taxes_an_opponents_spell_for_itself_and_later_granted_flying_only() {
    let mut g = scenario(Q);
    let source = put(&mut g, P, "Jubilant Skybonder", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let ground = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Jubilant Skybonder", Zone::Battlefield);
    let spell = put(&mut g, Q, "Shock", Zone::Hand);
    g.add_counter(ally, CounterKind::Flying, 1);
    for (target, extra) in [(source, 2), (ally, 2), (ground, 0), (enemy, 0)] {
        let mut child = g.clone();
        child.state.players[1].mana = [0, 0, 0, 1, 0, extra];
        act(&mut child, Action::AnnounceCast { card: spell });
        iko::aim(&mut child, Target::Card(target));
        pay(&mut child);
        assert_eq!(child.state.players[1].mana, [0; 6]);
    }
    g.state.players[1].mana = [0, 0, 0, 1, 0, 1];
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
}

#[test]
fn wildbonder_lets_a_blocked_trampler_assign_everything_to_the_defending_player() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Proud Wildbonder", Zone::Battlefield);
    let attacker = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    assert!(g.may_assign_combat_damage_as_unblocked(source));
    assert!(!g.may_assign_combat_damage_as_unblocked(blocker));
    assert!(!g.may_assign_combat_damage_as_unblocked(attacker));
    g.add_counter(attacker, CounterKind::Trample, 1);
    attack(&mut g, attacker);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    resolve(&mut g);
    for accept in [true, false] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::ChooseDamageAsUnblocked {
                source: g.object_ref(attacker),
                accept,
            },
        );
        assert_eq!(child.state.players[1].life, if accept { 18 } else { 20 });
        assert_eq!(
            child.object_view(blocker).damage,
            if accept { 0 } else { 2 }
        );
        assert_eq!(child.object_view(attacker).zone, Zone::Graveyard);
    }
}

#[test]
fn howlbonder_requires_three_blockers_both_for_itself_and_a_new_menace_counter() {
    for self_attack in [true, false] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Sonorous Howlbonder", Zone::Battlefield);
        let attacker = if self_attack {
            source
        } else {
            let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
            g.add_counter(bear, CounterKind::Menace, 1);
            bear
        };
        let defenders = [0; 3].map(|_| put(&mut g, Q, "Bear Cub", Zone::Battlefield));
        attack(&mut g, attacker);
        let mut unblocked = g.clone();
        act(&mut unblocked, Action::FinishBlockers);
        for (i, blocker) in defenders.into_iter().enumerate() {
            act(&mut g, Action::Block { attacker, blocker });
            if i < 2 {
                reject(&mut g, Action::FinishBlockers);
            }
        }
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.state.blocks.len(), 3);
    }
}
