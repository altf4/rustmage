use super::*;

fn mode(g: &mut Game, card: CardId, mode: u16) {
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseMode { mode });
    pay(g);
}

#[test]
fn reinforcements_and_the_titan_make_and_enable_the_current_attackers_only() {
    let p = Player::P1;
    let mut g = scenario(p);
    let army = put(&mut g, p, "Dwarven Reinforcements", Zone::Hand);
    foretell_for_next_turn(&mut g, army, [0, 0, 0, 1, 0, 1]);
    pay(&mut g);
    settle(&mut g);
    let dwarves = factory_tokens(&g, p, 9300);
    assert_eq!(dwarves.len(), 2);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let titan = put(&mut g, p, "Doomskar Titan", Zone::Hand);
    g.state.players[p.index()].mana = [8; 6];
    cast(&mut g, titan, None);
    settle(&mut g);
    assert_eq!(stats(&g, titan), (5, 4));
    for id in dwarves {
        assert_eq!(stats(&g, id), (3, 1));
        assert!(g.object_view(id).keywords.contains(Keywords::HASTE));
    }
    assert_eq!(stats(&g, enemy), (2, 2));
    let late = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    declare(&mut g, titan);
    let amok = put(&mut g, p, "Run Amok", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: amok });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(late),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(titan),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, titan), (8, 7));
    assert!(g.object_view(titan).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn crush_marks_only_damaged_creatures_and_provoke_applies_the_printed_five_power_bonus() {
    let p = Player::P0;
    let mut g = scenario(p);
    let crush = put(&mut g, p, "Crush the Weak", Zone::Hand);
    let spell = put(&mut g, p, "Provoke the Trolls", Zone::Hand);
    let small = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let giant = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    cast(&mut g, crush, None);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Exile);
    assert_eq!(g.object_view(giant).damage, 2);
    cast(&mut g, spell, Some(Target::Card(giant)));
    settle(&mut g);
    assert_eq!(stats(&g, giant), (15, 10));
    assert_eq!(g.object_view(giant).damage, 5);
    let murder = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, murder, Some(Target::Card(giant)));
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Exile);
}

#[test]
fn cinderheart_randomly_hits_one_opposing_creature_and_preserves_the_same_result_on_restore() {
    let p = Player::P1;
    let mut g = scenario(p);
    let giant = put(&mut g, p, "Cinderheart Giant", Zone::Battlefield);
    let friend = put(&mut g, p, "Gigantosaurus", Zone::Battlefield);
    let enemies = std::array::from_fn::<_, 2, _>(|_| {
        put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield)
    });
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(giant)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    let mut damages = enemies.map(|id| g.object_view(id).damage);
    damages.sort();
    assert_eq!(damages, [0, 7]);
    assert_eq!(g.object_view(friend).damage, 0);
}

#[test]
fn the_two_omenpaths_modes_separate_the_restricted_mana_and_the_creature_bonus() {
    let p = Player::P1;
    for choice in [0, 1] {
        let mut g = scenario(p);
        let ours = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let spell = put(&mut g, p, "Open the Omenpaths", Zone::Hand);
        mode(&mut g, spell, choice);
        g.state.players[p.index()].mana = [0; 6];
        pass_pair(&mut g);
        if choice == 1 {
            assert_eq!(stats(&g, ours), (4, 3));
            assert_eq!(stats(&g, theirs), (3, 3));
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        } else {
            let colors = g
                .legal_actions()
                .into_iter()
                .filter(|a| matches!(a, Action::ChooseMana { .. }))
                .count();
            assert_eq!(colors, 10);
            branch(
                &mut g,
                Action::ChooseMana {
                    production: [0, 2, 0, 0, 2, 0],
                },
            );
            let creature = put(&mut g, p, "Grizzly Bears", Zone::Hand);
            let other = put(&mut g, p, "Divination", Zone::Hand);
            assert!(
                g.legal_actions()
                    .contains(&Action::AnnounceCast { card: creature })
            );
            reject(&mut g, Action::AnnounceCast { card: other });
        }
    }
}

#[test]
fn a_live_giant_funds_squash_and_smashing_success_counts_an_actual_artifact_destroyed() {
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    let squash = put(&mut g, p, "Squash", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: squash });
    put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast(&mut g, squash, Some(Target::Card(target)));
    settle(&mut g);
    assert_eq!(g.object_view(target).damage, 6);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    for (victim, treasures) in [("Mountain", 0), ("Short Bow", 1), ("Darksteel Colossus", 0)] {
        let mut b = g.clone();
        b.state.players[p.index()].mana = [8; 6];
        let success = put(&mut b, p, "Smashing Success", Zone::Hand);
        let doomed = put(&mut b, p.other(), victim, Zone::Battlefield);
        cast(&mut b, success, Some(Target::Card(doomed)));
        settle(&mut b);
        assert_eq!(factory_tokens(&b, p, 5302).len(), treasures);
    }
}

#[test]
fn dual_strike_copies_the_next_qualifying_spell_and_trickery_lets_the_target_controller_decline() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dual = put(&mut g, p, "Dual Strike", Zone::Hand);
    cast(&mut g, dual, None);
    settle(&mut g);
    let wipe = put(&mut g, p, "Fumigate", Zone::Hand);
    cast(&mut g, wipe, None);
    settle(&mut g);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(p.other())));
    assert_eq!(g.state.stack.len(), 2);
    for _ in 0..16 {
        if g.state.stack.is_empty() {
            break;
        }
        if g.legal_actions().contains(&Action::FinishStackTargets) {
            act(&mut g, Action::FinishStackTargets);
        } else {
            act(&mut g, Action::Pass);
        }
    }
    assert_eq!(g.state.players[p.other().index()].life, 16);

    let mut g = scenario(p);
    let hit = put(&mut g, p, "Hill Giant", Zone::Library);
    let same = put(&mut g, p, "Grizzly Bears", Zone::Library);
    for _ in 0..3 {
        put(&mut g, p, "Mountain", Zone::Library);
    }
    let creature = put(&mut g, p, "Grizzly Bears", Zone::Hand);
    let counter = put(&mut g, p.other(), "Tibalt's Trickery", Zone::Hand);
    cast(&mut g, creature, None);
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(creature)));
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p));
    assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(g.object_view(hit).zone, Zone::Exile);
    branch(&mut g, Action::FinishResolutionCasts);
    assert_eq!(g.object_view(hit).zone, Zone::Library);
    assert_eq!(g.object_view(same).zone, Zone::Library);
}

#[test]
fn immersturm_can_keep_the_hand_and_the_quakebringer_graveyard_trigger_needs_a_giant() {
    let p = Player::P0;
    let mut g = scenario(p);
    let raider = put(&mut g, p, "Immersturm Raider", Zone::Hand);
    let land = put(&mut g, p, "Mountain", Zone::Hand);
    cast(&mut g, raider, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(land).zone, Zone::Hand);
    assert_eq!(decline.state.players[p.index()].cards_drawn_this_turn, 0);
    act(&mut g, Action::Discard { card: land });
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    for live in [false, true] {
        let mut branch = scenario(p);
        put(&mut branch, p, "Quakebringer", Zone::Graveyard);
        if live {
            put(&mut branch, p, "Quakebringer", Zone::Battlefield);
        }
        branch.begin_step(Step::Upkeep);
        branch.prepare_triggers();
        settle_choices(&mut branch);
        assert_eq!(
            branch.state.players[p.other().index()].life,
            if live { 16 } else { 20 }
        );
        branch.gain_life(p.other(), 1);
        assert_eq!(
            branch.state.players[p.other().index()].life,
            if live { 16 } else { 21 }
        );
    }
}

#[test]
fn snow_mana_paid_to_fumarole_returns_as_persistent_colorless_and_brawl_checks_three_permanents() {
    let p = Player::P0;
    let mut g = scenario(p);
    g.create_tokens(p, Card::from_catalogue_id(9303), 1, false);
    let manalith = factory_tokens(&g, p, 9303)[0];
    let fumarole = put(&mut g, p, "Tundra Fumarole", Zone::Hand);
    let marked = put(&mut g, p.other(), "Gigantosaurus", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 2, 0, 0];
    choose(
        &mut g,
        |a| matches!(a,Action::ActivateMana {card,production,..} if *card==manalith && *production==[0,1,0,0,0,0]),
    );
    cast(&mut g, fumarole, Some(Target::Card(marked)));
    settle(&mut g);
    assert_eq!(g.object_view(marked).damage, 4);
    assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 0, 1]);
    g.begin_step(Step::BeginCombat);
    assert_eq!(g.state.players[p.index()].mana[5], 1);

    for snow in [2, 3] {
        let mut b = scenario(p);
        b.create_tokens(p, Card::from_catalogue_id(9303), snow, false);
        let bear = put(&mut b, p, "Grizzly Bears", Zone::Battlefield);
        let giant = put(&mut b, p.other(), "Hill Giant", Zone::Battlefield);
        let brawl = put(&mut b, p, "Blizzard Brawl", Zone::Hand);
        announce(&mut b, brawl, &[Target::Card(bear), Target::Card(giant)]);
        settle(&mut b);
        assert_eq!(
            b.object_view(bear).zone,
            if snow == 3 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            b.object_view(giant).zone,
            if snow == 3 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}
