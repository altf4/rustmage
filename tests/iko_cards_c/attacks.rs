use super::*;

#[test]
fn wolfbear_requires_a_human_target_but_waits_to_set_base_stats_until_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Exuberant Wolfbear", Zone::Battlefield);
    let human = put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Novice Inspector", Zone::Battlefield);
    g.add_counter(human, CounterKind::PlusOne, 1);
    attack(&mut g, &[bear]);
    reject(&mut g, Action::FinishTargets);
    reject(&mut g, target(foe));
    reject(&mut g, target(bear));
    aim(&mut g, Target::Card(human));
    let mut decline = g.clone();
    resolve(&mut decline);
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(stats(&decline, human), (2, 3));
    let pump = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, pump, Some(Target::Card(bear)));
    resolve(&mut g);
    for left in [false, true] {
        let mut child = g.clone();
        if left {
            let bounce = put(&mut child, p, "Unsummon", Zone::Hand);
            cast(&mut child, bounce, Some(Target::Card(bear)));
            resolve(&mut child);
        }
        resolve(&mut child);
        branch(&mut child, Action::ChooseOptional { accept: true });
        settle(&mut child);
        assert_eq!(stats(&child, human), (8, 8));
        child.finish_cleanup();
        assert_eq!(stats(&child, human), (2, 3));
    }
}

#[test]
fn koglas_fight_is_optional_but_destroying_a_defending_players_permanent_is_mandatory() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Kogla, the Titan Ape", Zone::Hand);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Honey Mammoth", Zone::Battlefield);
    let small = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut g, source, None);
    resolve(&mut g);
    reject(&mut g, target(ally));
    let mut lethal = g.clone();
    aim(&mut lethal, Target::Card(foe));
    settle(&mut lethal);
    for id in [source, foe] {
        assert_eq!(lethal.object_view(id).zone, Zone::Graveyard);
    }
    let mut fight = g.clone();
    aim(&mut fight, Target::Card(small));
    settle(&mut fight);
    assert_eq!(fight.object_view(source).damage, 2);
    assert_eq!(fight.object_view(small).zone, Zone::Graveyard);
    act(&mut g, Action::FinishTargets);
    settle(&mut g);
    assert_eq!(g.object_view(source).damage, 0);
    let artifact = put(&mut g, p.other(), "Treasure Vault", Zone::Battlefield);
    let enchantment = put(&mut g, p.other(), "Phyrexian Arena", Zone::Battlefield);
    let own = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    g.state.objects[source as usize].summoning_sick = false;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    let defender = g.object_ref(walker);
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: source,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    reject(&mut g, Action::FinishTargets);
    for id in [foe, own, walker] {
        reject(&mut g, target(id));
    }
    for id in [artifact, enchantment] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
    }
}

#[test]
fn kogla_returns_a_borrowed_human_to_its_owner_and_needs_a_legal_target_for_protection() {
    let p = Player::P1;
    let mut g = scenario(p);
    let ape = put(&mut g, p, "Kogla, the Titan Ape", Zone::Battlefield);
    let stolen = put(&mut g, p.other(), "Three Tree Mascot", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Novice Inspector", Zone::Battlefield);
    reject(&mut g, activation(ape, 0));
    g.record_control(g.object_ref(stolen), p, None);
    act(&mut g, activation(ape, 0));
    reject(&mut g, target(ape));
    reject(&mut g, target(enemy));
    aim(&mut g, Target::Card(stolen));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(stolen, Zone::Exile);
    settle(&mut stale);
    assert!(!stale.keywords(ape).contains(Keywords::INDESTRUCTIBLE));
    settle(&mut g);
    assert_eq!(g.object_view(stolen).zone, Zone::Hand);
    assert_eq!(g.hand_count(p.other()), 1);
    assert!(g.keywords(ape).contains(Keywords::INDESTRUCTIBLE));
    g.finish_cleanup();
    assert!(!g.keywords(ape).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn winota_counts_each_declared_nonhuman_and_can_send_a_changeling_at_a_different_defender() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let attackers = [
        "Winota, Joiner of Forces",
        "Three Tree Mascot",
        "Bear Cub",
        "Hill Giant",
    ]
    .map(|name| put(&mut g, p, name, Zone::Battlefield));
    let deeper = put(&mut g, p, "Novice Inspector", Zone::Library);
    for _ in 0..4 {
        put(&mut g, p, "Forest", Zone::Library);
    }
    let wrong = put(&mut g, p, "Bear Cub", Zone::Library);
    let entrant = put(&mut g, p, "Three Tree Mascot", Zone::Library);
    attack(&mut g, &attackers);
    triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    resolve(&mut g);
    assert_eq!(g.observe(p).library_selection.unwrap().remaining.len(), 6);
    assert!(g.observe(p.other()).library_selection.is_none());
    for card in [deeper, wrong] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    act(&mut g, Action::SelectLibrary { card: entrant });
    let rng = g.state.rng;
    act(&mut g, Action::FinishLibrarySelection);
    let defender = CombatDefender::Planeswalker(g.object_ref(walker));
    branch(&mut g, Action::ChooseEntryAttackingDefender { defender });
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.declared_attackers_this_turn(p), 4);
    assert_eq!(g.state.attackers.len(), 5);
    assert!(
        g.state
            .attackers
            .iter()
            .any(|row| row.card == entrant && row.defender == Some(defender))
    );
    assert!(g.object_view(entrant).tapped);
    assert!(g.keywords(entrant).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(g.top_library_card(p), Some(deeper));
    resolve(&mut g);
    assert!(
        g.legal_actions()
            .contains(&Action::SelectLibrary { card: deeper })
    );
    act(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert_eq!(g.object_view(deeper).zone, Zone::Library);
    g.finish_cleanup();
    assert!(!g.keywords(entrant).contains(Keywords::INDESTRUCTIBLE));
}
