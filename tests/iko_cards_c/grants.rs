use super::*;

#[test]
fn frondland_grants_the_tap_ability_only_while_the_creature_has_vigilance() {
    let p = Player::P1;
    let mut g = scenario(p);
    let provider = put(&mut g, p, "Frondland Felidar", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    let grantor = g.object_ref(provider);
    let use_grant = |source| Action::AnnounceCreatureGrant {
        source,
        grantor,
        ability: 0,
    };
    let subject = g.object_ref(bear);
    let foreign = g.object_ref(foe);
    reject(&mut g, use_grant(subject));
    reject(&mut g, use_grant(foreign));
    let mut itself = g.clone();
    itself.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut itself, use_grant(grantor));
    aim(&mut itself, Target::Card(foe));
    pay(&mut itself);
    assert_eq!(itself.state.players[p.index()].mana, [0; 6]);
    assert!(itself.object_view(provider).tapped);
    settle(&mut itself);
    assert!(itself.object_view(foe).tapped);
    g.add_counter(bear, CounterKind::Vigilance, 1);
    g.state.objects[bear as usize].summoning_sick = true;
    reject(&mut g, use_grant(subject));
    g.state.objects[bear as usize].summoning_sick = false;
    let mut lost = g.clone();
    lost.remove_all_counters(bear);
    reject(&mut lost, use_grant(subject));
    branch(&mut g, use_grant(subject));
    aim(&mut g, Target::Card(foe));
    pay(&mut g);
    assert!(g.object_view(bear).tapped);
    g.remove_all_counters(bear);
    g.move_object(provider, Zone::Exile);
    settle(&mut g);
    assert!(g.object_view(foe).tapped);
}

const KUDRO: &str = "General Kudro of Drannith";
const ENFORCER: &str = "General's Enforcer";

#[test]
fn kudro_buffs_other_humans_and_observes_itself_changelings_and_created_soldiers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let general = put(&mut g, p, KUDRO, Zone::Hand);
    let officer = put(&mut g, p, ENFORCER, Zone::Battlefield);
    let other = put(&mut g, p.other(), "Novice Inspector", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let mine = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let a = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    let b = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    let c = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    cast(&mut g, general, None);
    resolve(&mut g);
    reject(&mut g, target(mine));
    aim(&mut g, Target::Card(a));
    settle(&mut g);
    assert_eq!(stats(&g, general), (3, 3));
    assert_eq!(stats(&g, officer), (3, 4));
    assert_eq!(stats(&g, other), (1, 2));
    assert_eq!(stats(&g, bear), (2, 2));
    let all = put(&mut g, p, "Three Tree Mascot", Zone::Hand);
    cast(&mut g, all, None);
    resolve(&mut g);
    aim(&mut g, Target::Card(b));
    settle(&mut g);
    assert_eq!(stats(&g, all), (3, 2));
    act(&mut g, activation(officer, 0));
    aim(&mut g, Target::Card(mine));
    pay(&mut g);
    resolve(&mut g);
    aim(&mut g, Target::Card(c));
    settle(&mut g);
    for id in [a, b, c, mine] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    let soldiers = tokens(&g, p);
    assert_eq!(soldiers.len(), 1);
    let soldier = &soldiers[0];
    assert!(soldier.has_subtype("Human") && soldier.has_subtype("Soldier"));
    assert_eq!(soldier.colors, 1);
    assert_eq!(stats(&g, soldier.id), (2, 2));
    g.move_object(general, Zone::Exile);
    assert_eq!(stats(&g, soldier.id), (1, 1));
}

#[test]
fn kudro_can_sacrifice_itself_but_rechecks_target_power_after_losing_the_bonus() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, KUDRO, Zone::Battlefield);
    let big = put(&mut g, p.other(), "Exuberant Wolfbear", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Novice Inspector", Zone::Battlefield);
    let nonhuman = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activation(source, 0));
    let all = put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
    let human = put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    g.add_counter(human, CounterKind::PlusOne, 2);
    assert_eq!(stats(&g, human), (4, 5));
    act(&mut g, activation(source, 0));
    reject(&mut g, target(source));
    for victim in [big, human] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(victim));
        let sacrifice = |id| Action::ChooseAdditionalCost {
            object: g.object_ref(id),
        };
        for invalid in [enemy, nonhuman] {
            reject(&mut child, sacrifice(invalid));
        }
        act(&mut child, sacrifice(all));
        reject(&mut child, sacrifice(all));
        branch(&mut child, sacrifice(source));
        pay(&mut child);
        for id in [all, source] {
            assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        }
        assert_eq!(stats(&child, human), (3, 4));
        settle(&mut child);
        assert!(child.on_battlefield(human));
        assert_eq!(child.on_battlefield(big), victim != big);
    }
}

#[test]
fn enforcer_protects_only_our_legendary_humans_and_needs_a_creature_to_make_a_token() {
    let p = Player::P0;
    let mut g = scenario(p);
    let officer = put(&mut g, p, ENFORCER, Zone::Battlefield);
    let hero = put(&mut g, p, "Winota, Joiner of Forces", Zone::Battlefield);
    let foreign = put(
        &mut g,
        p.other(),
        "Winota, Joiner of Forces",
        Zone::Battlefield,
    );
    let ape = put(&mut g, p, "Kogla, the Titan Ape", Zone::Battlefield);
    let human = put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    for id in [officer, hero, foreign, ape, human] {
        assert_eq!(
            g.keywords(id).contains(Keywords::INDESTRUCTIBLE),
            id == hero
        );
    }
    let mut removed = g.clone();
    removed.move_object(officer, Zone::Exile);
    assert!(!removed.keywords(hero).contains(Keywords::INDESTRUCTIBLE));
    for (who, name, makes_token) in [
        (p, "Island", false),
        (p.other(), "Shock", false),
        (p.other(), "Bear Cub", true),
    ] {
        let mut child = g.clone();
        let target = put(&mut child, who, name, Zone::Graveyard);
        child.state.players[p.index()].mana = [1, 0, 1, 0, 0, 2];
        act(&mut child, activation(officer, 0));
        aim(&mut child, Target::Card(target));
        pay(&mut child);
        let mut stale = child.clone();
        stale.move_object(target, Zone::Hand);
        stale.move_object(target, Zone::Graveyard);
        settle(&mut stale);
        assert!(tokens(&stale, p).is_empty());
        settle(&mut child);
        assert_eq!(child.object_view(target).zone, Zone::Exile);
        assert_eq!(tokens(&child, p).len(), usize::from(makes_token));
    }
}
