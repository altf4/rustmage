use super::*;
const KOLVORI: &str = "Kolvori, God of Kinship // The Ringhart Crest";
fn pick_library(g: &mut Game, id: CardId) {
    let take = Action::SelectLibrary { card: id };
    reach(g, &take);
    act(g, take);
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(g, Action::FinishLibrarySelection);
    }
}
fn crew(g: &mut Game, gear: CardId, pilots: &[CardId]) {
    act(g, activation(gear, 0));
    for &id in pilots {
        let object = g.object_ref(id);
        act(g, Action::ChooseCrewer { object });
    }
    act(g, Action::FinishCrew);
    settle(g);
}
fn start_attack(g: &mut Game, ids: &[CardId]) {
    g.begin_step(Step::Attackers);
    g.state.pending = Pending::Attackers;
    for &id in ids {
        act(g, Action::Attack { card: id });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn elven_bows_optional_entry_payment_creates_and_equips_one_elf_and_equip_can_move_it() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let bow = enter(&mut g, p, "Elven Bow");
    let decline = Action::DeclineResolutionMana;
    reach(&mut g, &decline);
    let mut no = g.clone();
    act(&mut no, decline);
    settle(&mut no);
    assert!(creature_tokens(&no, p, 5310).is_empty());
    assert!(no.object_view(bow).attached_to.is_none());
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    let elf = creature_tokens(&g, p, 5310)[0].id;
    assert_eq!(g.object_view(bow).attached_to, Some(g.object_ref(elf)));
    assert_eq!(stats(&g, elf), (2, 3));
    assert!(g.keywords(elf).contains(Keywords::REACH));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    act(&mut g, activation(bow, 0));
    choose_target(&mut g, Target::Card(bear));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(stats(&g, bear), (3, 4));
    assert_eq!(stats(&g, elf), (1, 1));
}

#[test]
fn elvish_warmaster_creates_only_once_each_turn_and_pumps_the_existing_elf_cohort() {
    let p = Player::P1;
    let mut g = scenario(p);
    let lord = enter(&mut g, p, "Elvish Warmaster");
    assert!(creature_tokens(&g, p, 5310).is_empty());
    let one = enter(&mut g, p, "Llanowar Elves");
    settle(&mut g);
    let two = enter(&mut g, p, "Llanowar Elves");
    settle(&mut g);
    let tokens = creature_tokens(&g, p, 5310);
    assert_eq!(tokens.len(), 1);
    let rival = put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 5];
    act(&mut g, activation(lord, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, lord), (4, 4));
    for id in [one, two, tokens[0].id] {
        assert_eq!(stats(&g, id), (3, 3));
        assert!(g.keywords(id).contains(Keywords::DEATHTOUCH));
    }
    assert_eq!(stats(&g, rival), (1, 1));
    g.finish_cleanup();
    assert_eq!(stats(&g, lord), (2, 2));
}

#[test]
fn esikas_chariot_makes_two_cats_and_copies_the_friendly_token_chosen_when_it_attacks() {
    let p = Player::P0;
    let mut g = scenario(p);
    let chariot = enter(&mut g, p, "Esika's Chariot");
    settle(&mut g);
    let cats = creature_tokens(&g, p, 9301);
    assert_eq!(cats.len(), 2);
    let foreign = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.objects[chariot as usize].summoning_sick = false;
    let pilot = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    crew(&mut g, chariot, &[pilot]);
    assert_eq!(stats(&g, chariot), (4, 4));
    start_attack(&mut g, &[chariot]);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(pilot),
        },
    );
    choose_target(&mut g, Target::Card(cats[0].id));
    settle(&mut g);
    assert_eq!(creature_tokens(&g, p, 9301).len(), 3);
}

#[test]
fn kolvori_checks_current_legendary_count_and_looks_for_a_legendary_creature_among_six() {
    let p = Player::P1;
    let mut g = scenario(p);
    let god = put(&mut g, p, KOLVORI, Zone::Battlefield);
    put(&mut g, p, "Aegar, the Freezing Flame", Zone::Battlefield);
    let third = put(&mut g, p, "Vega, the Watcher", Zone::Battlefield);
    assert_eq!(stats(&g, god), (6, 6));
    assert!(g.keywords(god).contains(Keywords::VIGILANCE));
    g.move_object(third, Zone::Graveyard);
    assert_eq!(stats(&g, god), (2, 4));
    assert!(!g.keywords(god).contains(Keywords::VIGILANCE));
    let spell = put(&mut g, p, "Aegar, the Freezing Flame", Zone::Library);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Library);
    act(&mut g, activation(god, 0));
    pay(&mut g);
    let good = Action::SelectLibrary { card: spell };
    reach(&mut g, &good);
    assert!(g.observe(p.other()).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: bear });
    let mut skip = g.clone();
    act(&mut skip, Action::FinishLibrarySelection);
    settle(&mut skip);
    assert_eq!(skip.object_view(spell).zone, Zone::Library);
    pick_library(&mut g, spell);
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Hand);
}

#[test]
fn ringhart_crest_mana_funds_a_matching_or_legendary_creature_and_rejects_an_unrelated_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    let crest = put(&mut g, p, KOLVORI, Zone::Hand);
    act(&mut g, Action::AnnounceBack { card: crest });
    pay(&mut g);
    passes(&mut g);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Elf").unwrap()),
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(crest).card, Card::from_catalogue_id(9174));
    g.state.players[p.index()].mana = [0; 6];
    choose(
        &mut g,
        |a| matches!(a,Action::ActivateMana{card,production,..}if *card==crest&&*production==[0,0,0,0,1,0]),
    );
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Hand);
    let bear = put(&mut g, p, "Bear Cub", Zone::Hand);
    let legendary = put(&mut g, p, "Toski, Bearer of Secrets", Zone::Hand);
    let mut yes = g.clone();
    cast(&mut yes, elf, None);
    settle(&mut yes);
    assert!(yes.on_battlefield(elf));
    g.state.players[p.index()].mana[5] = 3;
    reject(&mut g, Action::AnnounceCast { card: bear });
    cast(&mut g, legendary, None);
    settle(&mut g);
    assert!(g.on_battlefield(legendary));
}

#[test]
fn path_to_the_world_tree_reveals_a_basic_then_pays_five_colors_to_affect_the_chosen_recipients() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let basic = put(&mut g, p, "Island", Zone::Library);
    let source = enter(&mut g, p, "Path to the World Tree");
    let search = Action::ChooseSearch { card: basic };
    reach(&mut g, &search);
    act(&mut g, search);
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_eq!(g.object_view(basic).zone, Zone::Hand);
    let creature = put(&mut g, q, "Grizzly Bears", Zone::Battlefield);
    g.state.players[p.index()].mana = [1, 1, 1, 1, 1, 2];
    act(&mut g, activation(source, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    for fight in [true, false] {
        let mut branch = g.clone();
        if fight {
            choose_target(&mut branch, Target::Card(creature));
        } else {
            act(&mut branch, Action::FinishTargets);
        }
        pay(&mut branch);
        assert_eq!(branch.object_view(source).zone, Zone::Graveyard);
        settle(&mut branch);
        assert_eq!(branch.state.players[p.index()].mana, [0; 6]);
        assert_eq!(branch.state.players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(
            (
                branch.state.players[p.index()].life,
                branch.state.players[q.index()].life
            ),
            (22, 18)
        );
        assert_eq!(creature_tokens(&branch, p, 5414).len(), 1);
        assert_eq!(branch.on_battlefield(creature), !fight);
    }
}

#[test]
fn toski_survives_destruction_must_attack_and_draws_once_for_each_damaging_creature() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let toski = put(&mut g, p, "Toski, Bearer of Secrets", Zone::Hand);
    cast(&mut g, toski, None);
    if g.actor() != Some(q) {
        act(&mut g, Action::Pass);
    }
    let cancel = put(&mut g, q, "Cancel", Zone::Hand);
    cast(&mut g, cancel, Some(Target::Spell(toski)));
    settle(&mut g);
    assert!(g.on_battlefield(toski));
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(toski)));
    settle(&mut g);
    assert!(g.on_battlefield(toski));
    g.state.objects[toski as usize].summoning_sick = false;
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.begin_step(Step::Attackers);
    g.state.pending = Pending::Attackers;
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: bear });
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: toski });
    act(&mut g, Action::FinishAttackers);
    reach(&mut g, &Action::FinishBlockers);
    act(&mut g, Action::FinishBlockers);
    for _ in 0..36 {
        if g.state.players[p.index()].cards_drawn_this_turn == 2 {
            break;
        }
        if let Some(r) = g.damage_assignment_range() {
            act(
                &mut g,
                Action::AssignDamage {
                    target: r.target,
                    amount: r.maximum,
                },
            );
        } else {
            choose(&mut g, |a| {
                matches!(a, Action::Pass | Action::PutTrigger { .. })
            });
        }
    }
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[q.index()].life, 17);
}

#[test]
fn firja_keeps_one_of_the_top_three_and_buries_the_other_two_on_its_controllers_second_spell() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Firja, Judge of Valor", Zone::Battlefield);
    assert!(
        g.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    let top = ["Opt", "Hill Giant", "Shock"].map(|name| put(&mut g, p, name, Zone::Library));
    let first = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, first, None);
    settle(&mut g);
    assert_eq!(g.top_library_card(p), Some(top[2]));
    let second = put(&mut g, p, "Bear Cub", Zone::Hand);
    cast(&mut g, second, None);
    pick_library(&mut g, top[0]);
    settle(&mut g);
    assert_eq!(g.object_view(top[0]).zone, Zone::Hand);
    for id in &top[1..] {
        assert_eq!(g.object_view(*id).zone, Zone::Graveyard);
    }
    let third = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    cast(&mut g, third, None);
    settle(&mut g);
    assert!(g.on_battlefield(third));
}

#[test]
fn harald_reveals_an_elf_warrior_or_tyvar_from_the_top_five_and_can_decline() {
    let p = Player::P1;
    let mut g = scenario(p);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Library);
    let warrior = put(&mut g, p, "Koll, the Forgemaster", Zone::Library);
    let walker = put(&mut g, p, "Tyvar, Jubilant Brawler", Zone::Library);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let source = enter(&mut g, p, "Harald, King of Skemfar");
    let finish = Action::FinishLibrarySelection;
    reach(&mut g, &finish);
    assert!(g.keywords(source).contains(Keywords::MENACE));
    reject(&mut g, Action::SelectLibrary { card: bear });
    for candidate in [elf, warrior, walker] {
        let mut branch = g.clone();
        pick_library(&mut branch, candidate);
        settle(&mut branch);
        assert_eq!(branch.object_view(candidate).zone, Zone::Hand);
    }
    act(&mut g, finish);
    settle(&mut g);
    assert_eq!(g.object_view(elf).zone, Zone::Library);
}

#[test]
fn narfi_gives_one_bonus_to_snow_or_zombie_friends_and_returns_tapped_for_three_snow() {
    let p = Player::P0;
    let mut g = scenario(p);
    let narfi = put(&mut g, p, "Narfi, Betrayer King", Zone::Graveyard);
    g.state.players[p.index()].mana = [0; 6];
    for i in 0..3 {
        reject(&mut g, activation(narfi, 0));
        let land = put(&mut g, p, "Snow-Covered Forest", Zone::Battlefield);
        act(&mut g, Action::TapMana { card: land });
        assert_eq!(g.state.players[p.index()].mana[4], i + 1);
    }
    let snow = put(&mut g, p, "Boreal Outrider", Zone::Battlefield);
    let zombie = put(&mut g, p, "Undead Butler", Zone::Battlefield);
    let ordinary = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    act(&mut g, activation(narfi, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(narfi).tapped);
    assert_eq!(stats(&g, narfi), (4, 3));
    assert_eq!(stats(&g, snow), (4, 3));
    assert_eq!(stats(&g, zombie), (2, 3));
    assert_eq!(stats(&g, ordinary), (2, 2));
}

#[test]
fn svella_makes_a_snow_manalith_and_looks_at_four_for_one_optional_free_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    let troll = put(&mut g, p, "Svella, Ice Shaper", Zone::Battlefield);
    assert!(g.object_view(troll).snow);
    let mut rock = g.clone();
    act(&mut rock, activation(troll, 0));
    pay(&mut rock);
    settle(&mut rock);
    let stone = creature_tokens(&rock, p, 9303)[0].id;
    assert!(rock.object_view(stone).snow);
    choose(
        &mut rock,
        |a| matches!(a,Action::ActivateMana{card,production,..}if *card==stone&&*production==[0,0,1,0,0,0]),
    );
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Library);
    let land = put(&mut g, p, "Island", Zone::Library);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 1, 6];
    act(&mut g, activation(troll, 1));
    pay(&mut g);
    let done = Action::FinishResolutionCasts;
    reach(&mut g, &done);
    assert!(
        g.observe(p).library_cast_look.is_some()
            && g.observe(p.other()).library_cast_look.is_none()
    );
    let mut skip = g.clone();
    act(&mut skip, done.clone());
    settle(&mut skip);
    assert_eq!(skip.object_view(bear).zone, Zone::Library);
    let object = g.object_ref(land);
    reject(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    let object = g.object_ref(bear);
    act(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    act(&mut g, done);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
}

#[test]
fn bloodline_pretender_chooses_as_it_enters_and_observes_only_other_matching_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = enter(&mut g, p, "Bloodline Pretender");
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::CreatureType(CreatureType::from_name("Bear").unwrap()),
        },
    );
    settle(&mut g);
    assert!(g.has_subtype(source, "Elf"));
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 0);
    for (name, expected) in [("Llanowar Elves", 0), ("Grizzly Bears", 1), ("Bear Cub", 2)] {
        enter(&mut g, p, name);
        settle(&mut g);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), expected);
    }
}

#[test]
fn colossal_plow_crews_for_six_power_then_gains_three_life_and_retains_only_its_white_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let plow = put(&mut g, p, "Colossal Plow", Zone::Battlefield);
    let dragon = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    let elf = put(&mut g, p, "Llanowar Elves", Zone::Battlefield);
    act(&mut g, activation(plow, 0));
    let object = g.object_ref(dragon);
    act(&mut g, Action::ChooseCrewer { object });
    reject(&mut g, Action::FinishCrew);
    let object = g.object_ref(elf);
    act(&mut g, Action::ChooseCrewer { object });
    act(&mut g, Action::FinishCrew);
    settle(&mut g);
    assert_eq!(stats(&g, plow), (6, 3));
    g.state.players[p.index()].mana = [0; 6];
    start_attack(&mut g, &[plow]);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    let plains = put(&mut g, p, "Plains", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: plains });
    assert_eq!(g.state.players[p.index()].mana[0], 4);
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].mana[0], 3);
}
