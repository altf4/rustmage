use super::*;
use crate::support::{put, reject, scenario, stats};

#[test]
fn a_fight_needs_both_participants_and_the_counter_mode_gives_the_spells_controller_the_payment() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let a = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let deny = put(&mut g, p, "Decisive Denial", Zone::Hand);
    let mut fight = g.clone();
    act(&mut fight, Action::AnnounceCast { card: deny });
    act(&mut fight, Action::ChooseMode { mode: 0 });
    reject(
        &mut fight,
        Action::ChooseTarget {
            target: Target::Card(b),
        },
    );
    act(
        &mut fight,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    reject(
        &mut fight,
        Action::ChooseTarget {
            target: Target::Card(a),
        },
    );
    act(
        &mut fight,
        Action::ChooseTarget {
            target: Target::Card(b),
        },
    );
    pay(&mut fight);
    let mut gone = fight.clone();
    let bounce = put(&mut gone, p, "Unsummon", Zone::Hand);
    begin_cast(&mut gone, bounce, None, None, &[Target::Card(a)]);
    finish(&mut gone);
    assert_eq!(gone.object_view(b).damage, 0);
    finish(&mut fight);
    assert_eq!(fight.object_view(a).zone, Zone::Graveyard);
    assert_eq!(fight.object_view(b).damage, 2);
    let draw = put(&mut g, q, "Quick Study", Zone::Hand);
    priority(&mut g, q);
    begin_cast(&mut g, draw, None, None, &[]);
    priority(&mut g, p);
    begin_cast(&mut g, deny, Some(1), None, &[Target::Spell(draw)]);
    g.state.players[q.index()].mana = [0, 0, 0, 0, 0, 3];
    resolve_top(&mut g);
    assert_eq!(g.actor(), Some(q));
    let mut yes = g.clone();
    checked(
        &mut yes,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 3],
        },
    );
    finish(&mut yes);
    assert_eq!(yes.state.players[q.index()].cards_drawn_this_turn, 2);
    act(&mut g, Action::DeclineResolutionMana);
    finish(&mut g);
    assert_eq!(g.state.players[q.index()].cards_drawn_this_turn, 0);
    assert_eq!(g.object_view(draw).zone, Zone::Graveyard);
}

#[test]
fn union_targets_and_exactly_one_color_reject_unrelated_permanents_and_honor_both_removal_modes() {
    let p = Player::P1;
    let mut root = scenario(p);
    let beast = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let land = put(&mut root, p.other(), "Forest", Zone::Battlefield);
    let metal = put(&mut root, p, "Short Bow", Zone::Battlefield);
    let enchant = put(&mut root, p.other(), "Phyrexian Arena", Zone::Battlefield);
    let multi = put(
        &mut root,
        p.other(),
        "Targ Nar, Demon-Fang Gnoll",
        Zone::Battlefield,
    );
    let walker = put(&mut root, p, "Mordenkainen", Zone::Battlefield);
    root.add_counter(walker, CounterKind::Loyalty, 5);
    for (name, mode, allowed, denied, destination) in [
        (
            "Fracture",
            None,
            vec![metal, enchant, walker],
            vec![beast, multi, land],
            Zone::Graveyard,
        ),
        (
            "Rip Apart",
            Some(1),
            vec![metal, enchant],
            vec![walker, beast, land],
            Zone::Graveyard,
        ),
        (
            "Vanishing Verse",
            None,
            vec![beast, enchant, walker],
            vec![multi, metal, land],
            Zone::Exile,
        ),
    ] {
        let mut g = root.clone();
        let spell = put(&mut g, p, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        if let Some(mode) = mode {
            act(&mut g, Action::ChooseMode { mode });
        }
        for id in denied {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        for id in allowed {
            let mut b = g.clone();
            act(
                &mut b,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
            pay(&mut b);
            finish(&mut b);
            assert_eq!(b.object_view(id).zone, destination, "{name}");
        }
    }
    let spell = put(&mut root, p, "Rip Apart", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    act(&mut root, Action::ChooseMode { mode: 0 });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(metal),
        },
    );
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    for id in [beast, walker] {
        let mut b = root.clone();
        act(
            &mut b,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        pay(&mut b);
        finish(&mut b);
        if id == walker {
            assert_eq!(b.counter_count(id, CounterKind::Loyalty), 2);
        } else {
            assert_eq!(b.object_view(id).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn permanent_counters_and_temporary_boosts_apply_to_their_distinct_groups_and_layers() {
    let p = Player::P1;
    let mut root = scenario(p);
    let target = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut root, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut root, p, "Exhilarating Elocution", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: spell });
    reject(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    act(
        &mut root,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    pay(&mut root);
    let mut fizzle = root.clone();
    let bounce = put(&mut fizzle, p, "Unsummon", Zone::Hand);
    begin_cast(&mut fizzle, bounce, None, None, &[Target::Card(target)]);
    finish(&mut fizzle);
    assert_eq!(stats(&fizzle, ally), (3, 3));
    finish(&mut root);
    assert_eq!(stats(&root, target), (4, 4));
    assert_eq!(root.counter_count(target, CounterKind::PlusOne), 2);
    assert_eq!(stats(&root, ally), (4, 4));
    assert_eq!(stats(&root, enemy), (2, 2));
    let square = put(&mut root, p, "Square Up", Zone::Hand);
    let mut other = root.clone();
    begin_cast(&mut other, square, None, None, &[Target::Card(enemy)]);
    finish(&mut other);
    assert_eq!(stats(&other, enemy), (4, 4));
    begin_cast(&mut root, square, None, None, &[Target::Card(target)]);
    finish(&mut root);
    assert_eq!(stats(&root, target), (6, 6));
    next_main(&mut root);
    assert_eq!(stats(&root, target), (4, 4));
    assert_eq!(stats(&root, ally), (3, 3));
}

#[test]
fn distinct_effective_creature_powers_and_a_prior_life_gain_determine_draw_and_cost() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    let ratio = put(&mut g, p, "Golden Ratio", Zone::Hand);
    begin_cast(&mut g, ratio, None, None, &[]);
    let mut fewer = g.clone();
    finish(&mut fewer);
    assert_eq!(fewer.state.players[p.index()].cards_drawn_this_turn, 2);
    let growth = put(&mut g, p, "Giant Growth", Zone::Hand);
    begin_cast(&mut g, growth, None, None, &[Target::Card(bear)]);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    let spear = put(&mut g, p, "Mortality Spear", Zone::Hand);
    let land = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 1, 0];
    reject(&mut g, Action::AnnounceCast { card: spear });
    let gain = put(&mut g, p, "Vampire Spawn", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 1, 2];
    begin_cast(&mut g, gain, None, None, &[]);
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].life, 22);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 1, 0];
    act(&mut g, Action::AnnounceCast { card: spear });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    pay(&mut g);
    finish(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn a_two_creature_spell_reduces_its_total_once_and_targetless_spells_keep_their_cost() {
    let p = Player::P0;
    let mut g = scenario(p);
    let reducer = put(&mut g, p, "Killian, Ink Duelist", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    assert!(
        g.keywords(reducer)
            .contains(Keywords::LIFELINK.union(Keywords::MENACE))
    );
    let two = put(&mut g, p, "Hunter's Mark", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut g, Action::AnnounceCast { card: two });
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    begin_cast(
        &mut g,
        two,
        None,
        None,
        &[Target::Card(reducer), Target::Card(enemy)],
    );
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    let draw = put(&mut g, p, "Divination", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: draw });
}

#[test]
fn a_temporary_death_ability_returns_the_physical_owner_while_an_independent_watch_uses_the_caster()
{
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let victim = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    root.change_controller(root.object_ref(victim), p);
    let gain = put(&mut root, p, "Infuse with Vitality", Zone::Hand);
    begin_cast(&mut root, gain, None, None, &[Target::Card(victim)]);
    let mut stale = root.clone();
    let bounce = put(&mut stale, p, "Unsummon", Zone::Hand);
    begin_cast(&mut stale, bounce, None, None, &[Target::Card(victim)]);
    finish(&mut stale);
    assert_eq!(stale.state.players[p.index()].life, 20);
    finish(&mut root);
    assert_eq!(root.state.players[p.index()].life, 22);
    assert!(root.keywords(victim).contains(Keywords::DEATHTOUCH));
    let mark = put(&mut root, p, "Make Your Mark", Zone::Hand);
    begin_cast(&mut root, mark, None, None, &[Target::Card(victim)]);
    finish(&mut root);
    assert_eq!(stats(&root, victim), (4, 3));
    let old = root.object_ref(victim);
    let kill = put(&mut root, p, "Murder", Zone::Hand);
    begin_cast(&mut root, kill, None, None, &[Target::Card(victim)]);
    finish(&mut root);
    assert_ne!(root.object_ref(victim), old);
    let returned = root.object_view(victim);
    assert_eq!(
        (
            returned.zone,
            returned.owner,
            returned.controller,
            returned.tapped
        ),
        (Zone::Battlefield, q, q, true)
    );
    assert!(!returned.keywords.contains(Keywords::DEATHTOUCH));
    assert_eq!(stats(&root, victim), (3, 3));
    assert_eq!(factory(&root, p, 5472).len(), 1);
    assert!(factory(&root, q, 5472).is_empty());
}
