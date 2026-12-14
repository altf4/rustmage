use super::*;

#[test]
fn the_attacking_cleric_recovers_only_a_creature_in_its_controllers_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let recruiter = put(&mut g, p, "Draugr Recruiter", Zone::Battlefield);
    let bearer = put(&mut g, p, "Grizzly Bears", Zone::Graveyard);
    let land = put(&mut g, p, "Mountain", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    reject(&mut g, activation(recruiter, 0));
    declare(&mut g, recruiter);
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 3];
    act(&mut g, activation(recruiter, 0));
    for id in [land, enemy] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(bearer).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    reject(&mut g, activation(recruiter, 0));
}

#[test]
fn birgi_allows_two_drains_and_the_raider_counts_each_paid_activation() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Birgi, God of Storytelling", Zone::Battlefield);
    let raider = put(&mut g, p, "Frenzied Raider", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Frenzied Raider", Zone::Battlefield);
    let elf = put(&mut g, p, "Duskwielder", Zone::Battlefield);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut g, shock, Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 1, 0, 0]);
    g.begin_step(Step::BeginCombat);
    assert_eq!(g.state.players[p.index()].mana[3], 1);
    pass_pair(&mut g);
    act(&mut g, Action::Attack { card: elf });
    act(&mut g, Action::FinishAttackers);
    g.state.players[p.index()].mana[5] = 1;
    for _ in 0..2 {
        act(&mut g, activation(elf, 0));
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        finish_targets(&mut g);
        pay(&mut g);
        settle(&mut g);
    }
    g.state.players[p.index()].mana[5] = 1;
    reject(&mut g, activation(elf, 0));
    assert_eq!(stats(&g, raider), (4, 4));
    assert_eq!(stats(&g, opposing), (2, 2));
    assert_eq!(g.state.players[p.index()].life, 22);
    assert_eq!(g.state.players[p.other().index()].life, 16);
}

#[test]
fn a_dragon_reduces_the_boast_for_its_own_flying_token_and_the_dwarf_makes_its_printed_factory() {
    let p = Player::P0;
    for (name, factory, expected, generic) in [
        ("Dragonkin Berserker", 5288, (5, 5), 3),
        ("Fearless Liberator", 9300, (2, 1), 2),
    ] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
        declare(&mut g, source);
        g.state.players[p.index()].mana = [0, 0, 0, 1, 0, generic - 1];
        reject(&mut g, activation(source, 0));
        g.state.players[p.index()].mana[5] += 1;
        activate(&mut g, source, 0, &[]);
        settle(&mut g);
        let tokens = factory_tokens(&g, p, factory);
        assert_eq!(tokens.len(), 1);
        assert_eq!(stats(&g, tokens[0]), expected);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        if factory == 5288 {
            assert!(g.object_view(tokens[0]).keywords.contains(Keywords::FLYING));
            assert!(
                g.object_view(source)
                    .keywords
                    .contains(Keywords::FIRST_STRIKE)
            );
        }
    }
}

#[test]
fn arni_can_decline_the_base_power_set_while_the_pup_adds_to_its_existing_power() {
    let p = Player::P0;
    for (name, expected) in [("Arni Brokenbrow", (6, 3)), ("Fearless Pup", (3, 1))] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        put(&mut g, p, "Serra Angel", Zone::Battlefield);
        let titan = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        g.add_counter(titan, CounterKind::PlusOne, 2);
        declare(&mut g, source);
        activate(&mut g, source, 0, &[]);
        if name == "Arni Brokenbrow" {
            pass_pair(&mut g);
            let mut decline = g.clone();
            act(&mut decline, Action::ChooseOptional { accept: false });
            assert_eq!(stats(&decline, source), (3, 3));
            branch(&mut g, Action::ChooseOptional { accept: true });
            assert!(g.object_view(source).keywords.contains(Keywords::HASTE));
        } else {
            settle(&mut g);
            assert!(
                g.object_view(source)
                    .keywords
                    .contains(Keywords::FIRST_STRIKE)
            );
        }
        assert_eq!(stats(&g, source), expected);
    }
}

#[test]
fn the_mobs_damage_goes_to_the_chosen_player_and_varragoths_target_remembers_the_top() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mob = put(&mut g, p, "Hagi Mob", Zone::Battlefield);
    declare(&mut g, mob);
    activate(&mut g, mob, 0, &[Target::Player(p.other())]);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 19);

    let mut g = scenario(p);
    let tutor = put(&mut g, p, "Varragoth, Bloodsky Sire", Zone::Battlefield);
    let selected = put(&mut g, p.other(), "Mountain", Zone::Library);
    declare(&mut g, tutor);
    activate(&mut g, tutor, 0, &[Target::Player(p.other())]);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    assert!(g.observe(p).search_choice.is_none());
    act(&mut g, Action::ChooseSearch { card: selected });
    branch(&mut g, Action::FinishSearch);
    assert_eq!(
        g.state.players[p.other().index()].library.last(),
        Some(&selected)
    );
    assert!(g.observe(p).known_library_top[p.other().index()].is_none());
}

#[test]
fn the_valkyrie_pays_a_creature_before_the_opponent_chooses_a_creature_or_walker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let angel = put(&mut g, p, "Eradicator Valkyrie", Zone::Battlefield);
    assert!(
        g.object_view(angel)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    let fodder = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 4);
    declare(&mut g, angel);
    act(&mut g, activation(angel, 0));
    additional(&mut g, fodder);
    pay_if_offered(&mut g);
    assert_eq!(g.object_view(fodder).zone, Zone::Graveyard);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p.other()));
    for chosen in [opposing, walker] {
        let mut selected = g.clone();
        resolution_object(&mut selected, chosen);
        settle(&mut selected);
        assert_eq!(selected.object_view(chosen).zone, Zone::Graveyard);
    }
}

#[test]
fn the_firewalker_and_the_horn_exile_one_or_two_exact_cards_and_allow_land_plays() {
    let p = Player::P1;
    for horn in [false, true] {
        let mut g = scenario(p);
        let source = if horn {
            let god = put(&mut g, p, "Birgi, God of Storytelling", Zone::Hand);
            act(&mut g, Action::AnnounceBack { card: god });
            pay(&mut g);
            settle(&mut g);
            let discard = put(&mut g, p, "Hill Giant", Zone::Hand);
            act(&mut g, activation(god, 0));
            additional(&mut g, discard);
            pay_if_offered(&mut g);
            assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
            god
        } else {
            let fighter = put(&mut g, p, "Tuskeri Firewalker", Zone::Battlefield);
            declare(&mut g, fighter);
            activate(&mut g, fighter, 0, &[]);
            fighter
        };
        let lower = put(&mut g, p, "Grizzly Bears", Zone::Library);
        let land = put(&mut g, p, "Mountain", Zone::Library);
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Exile);
        assert_eq!(
            g.object_view(lower).zone,
            if horn { Zone::Exile } else { Zone::Library }
        );
        g.move_object(source, Zone::Graveyard);
        g.begin_step(Step::Main2);
        let play = Action::PlayLand { card: land };
        act(&mut g, play);
        assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    }
}
