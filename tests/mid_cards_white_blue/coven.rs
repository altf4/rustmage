use super::*;

#[test]
fn ambitious_farmhand_searches_for_basic_plains_and_transforms_with_coven() {
    let p = Player::P0;
    let mut g = scenario(p);
    let farm = put(&mut g, p, "Ambitious Farmhand", Zone::Hand);
    let basic = put(&mut g, p, "Plains", Zone::Library);
    let island = put(&mut g, p, "Island", Zone::Library);
    let dual = put(&mut g, p, "Sacred Foundry", Zone::Library);
    cast(&mut g, farm, None);
    resolve_top(&mut g);
    resolve_top(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(basic).zone, Zone::Library);
    act(&mut g, Action::ChooseOptional { accept: true });
    for card in [island, dual] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    act(&mut g, Action::ChooseSearch { card: basic });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(basic).zone, Zone::Hand);
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activate(farm, 0));
    let third = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    act(&mut g, activate(farm, 0));
    pay(&mut g);
    g.move_object(third, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(farm).card.name(), "Seasoned Cathar");
    assert_eq!(stats(&g, farm), (3, 3));
    assert!(g.keywords(farm).contains(Keywords::LIFELINK));
}
#[test]
fn combat_coven_rechecks_the_three_distinct_powers() {
    let p = Player::P0;
    for (name, grant) in [
        ("Candlegrove Witch", Keywords::FLYING),
        ("Ritual Guardian", Keywords::LIFELINK),
        ("Duelcraft Trainer", Keywords::DOUBLE_STRIKE),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        let one = put(&mut g, p, "Goldhound", Zone::Battlefield);
        let third = put(
            &mut g,
            p,
            if name == "Candlegrove Witch" {
                "Hill Giant"
            } else {
                "Bear Cub"
            },
            Zone::Battlefield,
        );
        g.begin_step(Step::BeginCombat);
        g.prepare_triggers();
        let recipient = if name == "Duelcraft Trainer" {
            assert!(g.keywords(source).contains(Keywords::FIRST_STRIKE));
            trigger_target(&mut g, Target::Card(one));
            one
        } else {
            source
        };
        let mut fail = g.clone();
        fail.move_object(third, Zone::Graveyard);
        settle(&mut fail);
        assert!(!fail.keywords(recipient).contains(grant));
        settle(&mut g);
        assert!(g.keywords(recipient).contains(grant));
    }
}
#[test]
fn ritual_of_hope_counts_distinct_powers_on_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p, "Goldhound", Zone::Battlefield);
    let large = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Ritual of Hope", Zone::Hand);
    cast(&mut g, spell, None);
    let mut fewer = g.clone();
    fewer.move_object(large, Zone::Exile);
    settle(&mut fewer);
    assert_eq!(stats(&fewer, bear), (3, 3));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 3));
    assert_eq!(stats(&g, foe), (2, 2));
}
#[test]
fn sungold_sentinel_exiles_on_entry_and_attack_and_chooses_a_color() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Sungold Sentinel", Zone::Hand);
    let dead = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    cast(&mut g, source, None);
    resolve_top(&mut g);
    target_card(&mut g, dead);
    settle(&mut g);
    assert_eq!(g.object_view(dead).zone, Zone::Exile);
    reject(&mut g, activate(source, 0));
    put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p, "Goldhound", Zone::Battlefield);
    let red = put(&mut g, p.other(), "Goblin Piker", Zone::Battlefield);
    let green = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, activate(source, 0));
    pay(&mut g);
    resolve_top(&mut g);
    act(
        &mut g,
        Action::ChooseResolutionColor {
            color: ChoiceColor::Red,
        },
    );
    settle(&mut g);
    assert!(!g.can_block_pair(red, source));
    assert!(g.can_block_pair(green, source));
    let shock = put(&mut g, p.other(), "Shock", Zone::Hand);
    act(&mut g, Action::Pass);
    act(&mut g, Action::AnnounceCast { card: shock });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    target_card(&mut g, green);
    pay(&mut g);
    settle(&mut g);
    g.state.objects[source as usize].summoning_sick = false;
    attack(&mut g, source);
    trigger_target(&mut g, Target::Card(shock));
    settle(&mut g);
    assert_eq!(g.object_view(shock).zone, Zone::Exile);
}
#[test]
fn flare_of_faith_checks_human_at_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let human = put(&mut g, p, "Cathar Commando", Zone::Battlefield);
    let spell = put(&mut g, p, "Flare of Faith", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(human)));
    let mut unchanged = g.clone();
    settle(&mut unchanged);
    assert_eq!(stats(&unchanged, human), (6, 4));
    assert!(unchanged.keywords(human).contains(Keywords::INDESTRUCTIBLE));
    let serpent = put(&mut g, p, "Serpentine Ambush", Zone::Hand);
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    cast(&mut g, serpent, Some(Target::Card(human)));
    settle(&mut g);
    assert_eq!(stats(&g, human), (7, 7));
    assert!(!g.keywords(human).contains(Keywords::INDESTRUCTIBLE));
}
