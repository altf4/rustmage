use super::*;

#[test]
fn gnottvold_recluse_can_block_a_flier_and_grizzled_outrider_has_its_printed_body() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spider = enter(&mut g, p, "Gnottvold Recluse");
    let rider = enter(&mut g, p, "Grizzled Outrider");
    let angel = put(&mut g, p.other(), "Serra Angel", Zone::Battlefield);
    assert_eq!(stats(&g, spider), (4, 2));
    assert_eq!(stats(&g, rider), (5, 5));
    assert!(g.keywords(spider).contains(Keywords::REACH));
    g.state.active = p.other();
    assert!(g.can_block_pair(spider, angel));
    assert!(!g.can_block_pair(rider, angel));
}

#[test]
fn elderleaf_creates_one_elf_and_gladewalker_can_put_the_counter_on_either_players_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mentor = enter(&mut g, p, "Elderleaf Mentor");
    settle(&mut g);
    let tokens = creature_tokens(&g, p, 5310);
    assert_eq!(tokens.len(), 1);
    let elf = tokens[0].id;
    assert_eq!(stats(&g, elf), (1, 1));
    assert!(g.has_subtype(elf, "Elf") && g.has_subtype(elf, "Warrior"));
    assert_eq!(stats(&g, mentor), (3, 2));
    let rival = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let changeling = enter(&mut g, p, "Guardian Gladewalker");
    assert!(g.has_subtype(changeling, "God") && g.has_subtype(changeling, "Elf"));
    for id in [rival, elf, changeling] {
        let mut branch = g.clone();
        choose_target(&mut branch, Target::Card(id));
        settle(&mut branch);
        assert_eq!(branch.counter_count(id, CounterKind::PlusOne), 1);
    }
}

#[test]
fn ravenous_lindwurm_gains_four_for_only_its_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    let wurm = enter(&mut g, p, "Ravenous Lindwurm");
    settle(&mut g);
    assert_eq!(stats(&g, wurm), (6, 6));
    assert_eq!(g.state.players[p.index()].life, 24);
    assert_eq!(g.state.players[p.other().index()].life, 20);
}

#[test]
fn mammoth_growth_and_sarulfs_packmate_use_their_individual_foretell_costs_and_resolve() {
    let p = Player::P0;
    for (name, generic) in [("Mammoth Growth", 0), ("Sarulf's Packmate", 1)] {
        let mut g = scenario(p);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut g, p, name, Zone::Hand);
        let reference = g.object_ref(spell);
        act(&mut g, Action::AnnounceForetell { object: reference });
        choose(&mut g, |a| matches!(a, Action::PayForetell { .. }));
        let object = g.object_ref(spell);
        let reveal = Action::AnnounceForetold {
            object,
            face: CastFace::Normal,
            flash_surcharge: false,
        };
        reject(&mut g, reveal.clone());
        assert!(
            g.observe(p.other())
                .foretold_cards
                .iter()
                .any(|row| row.object.is_none())
        );
        let turn = g.state.turn;
        for _ in 0..100 {
            if g.state.turn > turn && g.state.active == p && g.state.step == Step::Main1 {
                break;
            }
            choose(&mut g, |a| {
                matches!(
                    a,
                    Action::Pass | Action::FinishAttackers | Action::FinishBlockers
                )
            });
        }
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, generic];
        let drawn = g.state.players[p.index()].cards_drawn_this_turn;
        act(&mut g, reveal);
        if generic == 0 {
            choose_target(&mut g, Target::Card(bear));
        }
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        if generic == 0 {
            assert_eq!(stats(&g, bear), (6, 6));
            g.finish_cleanup();
            assert_eq!(stats(&g, bear), (2, 2));
        } else {
            assert_eq!(g.object_view(spell).zone, Zone::Battlefield);
            assert_eq!(stats(&g, spell), (3, 3));
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, drawn + 1);
        }
    }
}

#[test]
fn boreal_outrider_follows_the_actual_mana_for_the_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let watcher = put(&mut g, p, "Boreal Outrider", Zone::Battlefield);
    assert!(g.object_view(watcher).snow);
    let land = put(&mut g, p, "Snow-Covered Forest", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    act(&mut g, Action::TapMana { card: land });
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: elf });
    pay(&mut g);
    for spent in [0, 1] {
        let mut branch = g.clone();
        act(&mut branch, Action::ChooseManaLotSpend { amount: spent });
        settle(&mut branch);
        assert_eq!(
            branch.counter_count(elf, CounterKind::PlusOne),
            u64::from(spent)
        );
    }
}

#[test]
fn icehide_troll_requires_two_snow_mana_and_sculptor_untaps_an_opposing_snow_land() {
    let p = Player::P0;
    let mut g = scenario(p);
    let troll = put(&mut g, p, "Icehide Troll", Zone::Battlefield);
    let sculptor = put(&mut g, p, "Sculptor of Winter", Zone::Battlefield);
    let regular = put(&mut g, p, "Forest", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Snow-Covered Forest", Zone::Battlefield);
    g.state.objects[enemy as usize].tapped = true;
    assert!(g.object_view(troll).snow && g.object_view(sculptor).snow);
    act(&mut g, activation(sculptor, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(regular),
        },
    );
    choose_target(&mut g, Target::Card(enemy));
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    settle(&mut g);
    assert!(g.object_view(sculptor).tapped && !g.object_view(enemy).tapped);
    g.state.players[p.index()].mana = [0; 6];
    let first = put(&mut g, p, "Snow-Covered Forest", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: first });
    reject(&mut g, activation(troll, 0));
    let second = put(&mut g, p, "Snow-Covered Forest", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: second });
    act(&mut g, activation(troll, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(troll).tapped && g.keywords(troll).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(stats(&g, troll), (4, 3));
    g.finish_cleanup();
    assert!(!g.keywords(troll).contains(Keywords::INDESTRUCTIBLE));
    assert_eq!(stats(&g, troll), (2, 3));
}

#[test]
fn jaspera_sentinel_requires_another_creature_and_funeral_longboat_crews_at_one_power() {
    let p = Player::P0;
    let mut g = scenario(p);
    let s = put(&mut g, p, "Jaspera Sentinel", Zone::Battlefield);
    let make = Action::AnnounceMana {
        card: s,
        ability: 0,
        counter_payment: Counters::default(),
        production: [0, 0, 0, 1, 0, 0],
    };
    g.state.players[p.index()].mana = [0; 6];
    reject(&mut g, make.clone());
    let pilot = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    let mut boat_game = g.clone();
    act(&mut g, make);
    let witness = g.object_ref(pilot);
    act(&mut g, Action::ChooseAdditionalCost { object: witness });
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert!(g.object_view(s).tapped && g.object_view(pilot).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 1, 0, 0]);
    assert!(g.keywords(s).contains(Keywords::REACH));
    let boat = put(&mut boat_game, p, "Funeral Longboat", Zone::Battlefield);
    assert!(!boat_game.is_creature(boat));
    act(&mut boat_game, activation(boat, 0));
    let object = boat_game.object_ref(pilot);
    act(&mut boat_game, Action::ChooseCrewer { object });
    act(&mut boat_game, Action::FinishCrew);
    settle(&mut boat_game);
    assert!(boat_game.is_creature(boat) && boat_game.keywords(boat).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&boat_game, boat), (3, 3));
}
