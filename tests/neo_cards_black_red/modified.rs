use super::spells_and_activations::{choose_target, commit_cost};
use super::*;

#[test]
fn removing_the_last_modification_after_cast_preserves_the_printed_bonus() {
    let p = Player::P0;
    for name in ["Lethal Exploit", "Flame Discharge"] {
        let mut g = scenario(p);
        let m = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let victim = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
        g.add_counter(m, CounterKind::Charge, 1);
        let source = put(&mut g, p, name, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: source });
        if name == "Flame Discharge" {
            act(&mut g, Action::ChooseX { value: 1 });
        }
        choose_target(&mut g, Target::Card(victim));
        pay(&mut g);
        g.move_object(m, Zone::Exile);
        settle(&mut g);
        if name == "Flame Discharge" {
            assert_eq!(g.object_view(victim).damage, 3);
        } else {
            assert_eq!(stats(&g, victim), (7, 7));
        }
    }
}

#[test]
fn artifact_and_enchantment_conditions_follow_each_cards_timing() {
    let p = Player::P1;
    let mut g = scenario(p);
    let blade = put(&mut g, p, "Nezumi Bladeblesser", Zone::Battlefield);
    assert!(!g.keywords(blade).contains(Keywords::DEATHTOUCH));
    let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
    assert!(g.keywords(blade).contains(Keywords::DEATHTOUCH));
    assert!(!g.keywords(blade).contains(Keywords::MENACE));
    let enchant = put(&mut g, p, "Tempered in Solitude", Zone::Battlefield);
    assert!(g.keywords(blade).contains(Keywords::MENACE));
    let kami = put(&mut g, p, "Kami of Terrible Secrets", Zone::Hand);
    cast(&mut g, kami, None);
    pair(&mut g);
    let mut removed = g.clone();
    removed.move_object(enchant, Zone::Exile);
    settle(&mut removed);
    assert_eq!(removed.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.state.players[p.index()].life, 21);
    let ink = put(&mut g, p, "Assassin's Ink", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 0];
    cast(&mut g, ink, Some(Target::Card(kami)));
    settle(&mut g);
    assert_eq!(g.object_view(kami).zone, Zone::Graveyard);
    g.move_object(artifact, Zone::Graveyard);
    assert!(!g.keywords(blade).contains(Keywords::DEATHTOUCH));
    let vehicle = put(&mut g, p, "Mukotai Soulripper", Zone::Graveyard);
    let salvage = put(&mut g, p, "Okiba Salvage", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 2, 0, 0, 3];
    cast(&mut g, salvage, Some(Target::Card(vehicle)));
    settle(&mut g);
    assert!(g.on_battlefield(vehicle));
    assert_eq!(g.object_view(vehicle).counters.get(CounterKind::PlusOne), 2);
}

#[test]
fn modified_attack_triggers_sample_the_correct_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let raiju = put(&mut g, p, "Thundering Raiju", Zone::Battlefield);
    let keeper = put(&mut g, p, "Akki Ember-Keeper", Zone::Battlefield);
    let renegade = put(&mut g, p, "Upriser Renegade", Zone::Battlefield);
    let goro = put(
        &mut g,
        p,
        "Goro-Goro, Disciple of Ryusei",
        Zone::Battlefield,
    );
    let source = put(&mut g, p, "Unforgiving One", Zone::Battlefield);
    let grave = put(&mut g, p, "Dockside Chef", Zone::Graveyard);
    g.add_counter(raiju, CounterKind::Charge, 1);
    assert_eq!(stats(&g, renegade), (3, 3));
    act(&mut g, activate(goro, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(keeper).contains(Keywords::HASTE));
    reject(&mut g, activate(goro, 1));
    g.begin_step(Step::BeginCombat);
    pair(&mut g);
    act(&mut g, Action::Attack { card: raiju });
    act(&mut g, Action::FinishAttackers);
    choose_target(&mut g, Target::Card(keeper));
    settle(&mut g);
    assert_eq!(stats(&g, renegade), (5, 3));
    assert_eq!(g.state.players[p.other().index()].life, 19);
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 3];
    act(&mut g, activate(goro, 1));
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.state
            .objects
            .iter()
            .any(|o| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(7497))
    );
    g.move_object(keeper, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert!(
        g.state
            .objects
            .iter()
            .any(|o| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(7492))
    );
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: source });
    act(&mut g, Action::FinishAttackers);
    choose_target(&mut g, Target::Card(grave));
    settle(&mut g);
    assert!(g.on_battlefield(grave));
}

#[test]
fn linear_lookup_for_march_lands_outside_sorcery_timing() {
    let p = Player::P0;
    let mut game = scenario(p);
    let n = 48;
    let card = put(&mut game, p, "March of Reckless Joy", Zone::Hand);
    for _ in 0..n {
        put(&mut game, p, "Forest", Zone::Library);
    }
    game.state.players[p.index()].mana = [0, 0, 0, n as u32 + 1, 0, 0];
    act(&mut game, Action::AnnounceCast { card });
    act(&mut game, Action::ChooseX { value: n as u32 });
    act(&mut game, Action::ChooseX { value: 0 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::PlayExileAllowanceLand { .. }))
            .count(),
        n
    );
    game.state.step = Step::BeginCombat;
    Game::take_relation_reads();
    let actions = game.legal_actions();
    let reads = Game::take_relation_reads();
    assert!(
        !actions
            .iter()
            .any(|a| matches!(a, Action::PlayExileAllowanceLand { .. }))
    );
    assert!(reads <= 8 * n, "{reads} allowance reads for {n} lands");
}

#[test]
fn marches_share_pitch_costs_and_keep_their_individual_resolution() {
    let p = Player::P0;
    for (name, pitch, color) in [
        ("March of Wretched Sorrow", "Dockside Chef", 2),
        ("March of Reckless Joy", "Akki Ronin", 3),
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        let material = put(&mut g, p, pitch, Zone::Hand);
        let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let one = put(&mut g, p, "Forest", Zone::Library);
        let two = put(&mut g, p, "Forest", Zone::Library);
        g.state.players[p.index()].mana = [0; 6];
        g.state.players[p.index()].mana[color] = 1;
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseX { value: 2 });
        act(&mut g, Action::ChooseX { value: 1 });
        if color == 2 {
            choose_target(&mut g, Target::Card(bear));
        }
        commit_cost(&mut g, material);
        assert_eq!(g.object_view(material).zone, Zone::Exile);
        settle(&mut g);
        if color == 2 {
            assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
            assert_eq!(g.state.players[p.index()].life, 22);
        } else {
            for id in [one, two] {
                assert_eq!(g.object_view(id).zone, Zone::Exile);
                assert!(g.legal_actions().iter().any(
                    |a| matches!(a,Action::PlayExileAllowanceLand{object,..} if object.card==id)
                ));
            }
        }
    }
}

#[test]
fn tapped_creatures_reduce_singularity_and_artifact_mana_value_funds_welder() {
    let p = Player::P0;
    let mut g = scenario(p);
    let welder = put(&mut g, p, "Scrap Welder", Zone::Battlefield);
    let mat = put(&mut g, p, "Hoard Hauler", Zone::Battlefield);
    let grave = put(&mut g, p, "Swiftfoot Boots", Zone::Graveyard);
    act(&mut g, activate(welder, 0));
    act(&mut g, Action::ChooseX { value: 4 });
    choose_target(&mut g, Target::Card(grave));
    commit_cost(&mut g, mat);
    settle(&mut g);
    assert!(g.on_battlefield(grave));
    assert!(g.keywords(grave).contains(Keywords::HASTE));
    assert_eq!(g.object_view(mat).zone, Zone::Graveyard);
    let spell = put(&mut g, p, "Explosive Singularity", Zone::Hand);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 7];
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseX { value: 1 });
    choose_target(&mut g, Target::Player(p.other()));
    commit_cost(&mut g, bear);
    settle(&mut g);
    assert!(g.object_view(bear).tapped);
    assert_eq!(g.state.players[p.other().index()].life, 10);
}
