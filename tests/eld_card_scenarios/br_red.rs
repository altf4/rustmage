//! Combat, spell payments and delayed control or cast permissions in red.
use crate::common::*;

#[test]
fn barge_in_can_pump_a_human_while_granting_trample_only_to_nonhuman_attackers() {
    let mut g = scenario(P1);
    let human = put(&mut g, P1, "Knight of Grace", Zone::Battlefield);
    let other = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let back = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, P1, "Barge In", Zone::Hand);
    attack(&mut g, &[human, other]);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(back));
    aim(&mut g, Target::Card(human));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(human, Zone::Exile);
    settle(&mut stale);
    assert!(!stale.keywords(other).contains(Keywords::TRAMPLE));
    settle(&mut g);
    assert_eq!(stats(&g, human), (4, 4));
    assert!(g.keywords(other).contains(Keywords::TRAMPLE));
    for id in [human, back] {
        assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, human), (2, 2));
    assert!(!g.keywords(other).contains(Keywords::TRAMPLE));
}

#[test]
fn a_paid_thrill_triggers_each_second_draw_watcher_once_on_the_opponents_turn() {
    for name in ["Bloodhaze Wolverine", "Irencrag Pyromancer", "Mad Ratter"] {
        let mut g = scenario(P1);
        let body = put(&mut g, P0, name, Zone::Battlefield);
        let thrill = put(&mut g, P0, "Thrill of Possibility", Zone::Hand);
        act(&mut g, Action::Pass);
        reject(&mut g, Action::AnnounceCast { card: thrill });
        let fuel = put(&mut g, P0, "Mountain", Zone::Hand);
        branch(&mut g, Action::AnnounceCast { card: thrill });
        assert!(g.observe(P1).additional_cost.is_none());
        additional(&mut g, &[fuel]);
        assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
        assert_eq!(g.hand_count(P0), 0);
        pass_pair(&mut g);
        if name == "Irencrag Pyromancer" {
            aim(&mut g, Target::Player(P1));
        }
        assert_eq!(g.state.stack.len(), 1, "{name}");
        assert_eq!(g.hand_count(P0), 2);
        settle(&mut g);
        g.draw_many(P0, 1);
        g.prepare_triggers();
        assert!(g.state.stack.is_empty(), "{name}");
        match name {
            "Bloodhaze Wolverine" => {
                assert_eq!(stats(&g, body), (3, 2));
                assert!(g.keywords(body).contains(Keywords::FIRST_STRIKE));
                g.finish_cleanup();
                assert_eq!(stats(&g, body), (2, 1));
                assert!(!g.keywords(body).contains(Keywords::FIRST_STRIKE));
            }
            "Irencrag Pyromancer" => assert_eq!(life(&g), [20, 17]),
            _ => {
                let rats = tokens(&g, P0);
                assert_eq!(rats.len(), 2);
                for rat in rats {
                    assert_eq!(rat.colors, 4);
                    assert!(rat.has_subtype("Rat"));
                    assert_eq!(stats(&g, rat.id), (1, 1));
                }
            }
        }
    }
}

#[test]
fn house_down_only_destroys_walls_and_locks_the_remaining_targets_out_of_blocking() {
    let mut g = scenario(P0);
    let wall = put(&mut g, P1, "Brimstone Trebuchet", Zone::Battlefield);
    let immune = put(&mut g, P1, "Brimstone Trebuchet", Zone::Battlefield);
    g.grant_keyword_effects(&[immune], g.object_ref(immune), Keywords::INDESTRUCTIBLE);
    let other = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, P0, "Blow Your House Down", Zone::Hand);
    let mut zero = g.clone();
    announce(&mut zero, spell, &[]);
    settle(&mut zero);
    assert!(zero.on_battlefield(wall));
    assert!(!zero.combat_restricted(other, false));
    announce(&mut g, spell, &[wall, immune, other].map(Target::Card));
    settle(&mut g);
    assert_eq!(g.object_view(wall).zone, Zone::Graveyard);
    for id in [immune, other] {
        assert!(g.on_battlefield(id) && g.combat_restricted(id, false));
    }
    g.finish_cleanup();
    for id in [immune, other] {
        assert!(!g.combat_restricted(id, false));
    }
}

#[test]
fn stomp_disables_prevention_for_the_whole_turn_and_the_giant_hits_either_spell_controller() {
    let mut g = scenario(P0);
    let body = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let backup = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    for id in [body, backup] {
        g.add_counter(id, CounterKind::Shield, 1);
    }
    let giant = put(&mut g, P0, "Bonecrusher Giant", Zone::Hand);
    adventure(&mut g, giant, Some(Target::Card(body)));
    settle(&mut g);
    assert_eq!(g.object_view(body).damage, 2);
    let hit = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, hit, Some(Target::Card(backup)));
    settle(&mut g);
    assert_eq!(g.object_view(backup).damage, 2);
    recast(&mut g, giant);
    for caster in [P0, P1] {
        let mut child = g.clone();
        let spell = put(&mut child, caster, "Shock", Zone::Hand);
        if caster == P1 {
            act(&mut child, Action::Pass);
        }
        cast(&mut child, spell, Some(Target::Card(giant)));
        assert_eq!(child.state.stack.len(), 2);
        settle(&mut child);
        assert_eq!(child.state.players[caster.index()].life, 18);
        assert_eq!(child.state.players[caster.other().index()].life, 20);
        assert_eq!(child.object_view(giant).damage, 2);
    }
    let king = put(&mut g, P0, "Kenrith, the Returned King", Zone::Battlefield);
    act(&mut g, activate(king, 1));
    aim(&mut g, Target::Card(giant));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(life(&g), [20, 20]);
    assert_eq!(stats(&g, giant), (5, 4));
}

#[test]
fn trebuchet_untaps_for_our_knight_and_trainer_requires_a_different_allied_knight() {
    let mut g = scenario(P0);
    let wall = put(&mut g, P0, "Brimstone Trebuchet", Zone::Battlefield);
    let opposing = put(&mut g, P1, "Knight of Grace", Zone::Battlefield);
    assert!(
        g.keywords(wall)
            .contains(Keywords::REACH.union(Keywords::DEFENDER))
    );
    for expected in [19, 18] {
        branch(&mut g, activate(wall, 0));
        if g.state.announcing.is_some() {
            pay(&mut g);
        }
        settle(&mut g);
        assert!(g.object_view(wall).tapped);
        assert_eq!(life(&g), [20, expected]);
        if expected == 19 {
            let knight = put(&mut g, P0, "Raging Redcap", Zone::Hand);
            cast(&mut g, knight, None);
            settle(&mut g);
            assert!(!g.object_view(wall).tapped);
        }
    }
    let knight = put(&mut g, P0, "Raging Redcap", Zone::Battlefield);
    g.state.objects[knight as usize].summoning_sick = true;
    g.move_object(wall, Zone::Hand);
    let trainer = put(&mut g, P0, "Burning-Yard Trainer", Zone::Hand);
    cast(&mut g, trainer, None);
    pass_pair(&mut g);
    for id in [opposing, trainer] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(knight));
    settle(&mut g);
    let both = Keywords::HASTE.union(Keywords::TRAMPLE);
    for id in [knight, trainer] {
        assert!(g.keywords(id).contains(both));
    }
    assert_eq!(stats(&g, knight), (3, 4));
    attack(&mut g, &[knight, trainer]);
    g.finish_cleanup();
    assert_eq!(stats(&g, knight), (1, 2));
    assert!(!g.keywords(knight).intersects(both));
}

#[test]
fn claim_the_firstborn_checks_mana_value_before_untapping_and_hastening() {
    let mut g = scenario(P1);
    let exact = put(&mut g, P0, "Vampire Nighthawk", Zone::Battlefield);
    let over = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    g.state.objects[exact as usize].tapped = true;
    let spell = put(&mut g, P1, "Claim the Firstborn", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(over));
    aim(&mut g, Target::Card(exact));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(exact).owner, P0);
    assert_eq!(g.object_view(exact).controller, P1);
    assert!(!g.object_view(exact).tapped);
    assert!(g.keywords(exact).contains(Keywords::HASTE));
    attack(&mut g, &[exact]);
    g.finish_cleanup();
    assert_eq!(g.object_view(exact).controller, P0);
    assert!(!g.keywords(exact).contains(Keywords::HASTE));
}

fn equip(g: &mut Game, gear: CardId, wearer: CardId, cost: u32) {
    branch(g, activate(gear, 0));
    aim(g, Target::Card(wearer));
    if g.state.announcing.is_some() {
        branch(
            g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 0, cost],
            },
        );
    }
    settle(g);
    assert_eq!(g.object_view(gear).attached_to, Some(g.object_ref(wearer)));
}

#[test]
fn crystal_slipper_recomputes_both_bearers_and_battle_display_requires_a_live_artifact() {
    let mut g = scenario(P0);
    let slipper = put(&mut g, P0, "Crystal Slipper", Zone::Battlefield);
    let [a, b] = [(); 2].map(|_| put(&mut g, P0, "Grizzly Bears", Zone::Battlefield));
    equip(&mut g, slipper, a, 1);
    assert_eq!(stats(&g, a), (3, 2));
    assert!(g.keywords(a).contains(Keywords::HASTE));
    equip(&mut g, slipper, b, 1);
    assert_eq!(stats(&g, a), (2, 2));
    assert!(!g.keywords(a).contains(Keywords::HASTE));
    assert_eq!(stats(&g, b), (3, 2));
    let breaker = put(&mut g, P0, "Embereth Shieldbreaker", Zone::Hand);
    branch(&mut g, Action::AnnounceAdventure { card: breaker });
    reject(&mut g, target(a));
    aim(&mut g, Target::Card(slipper));
    pay(&mut g);
    let mut stale = g.clone();
    stale.move_object(slipper, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.object_view(breaker).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(slipper).zone, Zone::Graveyard);
    assert_eq!(stats(&g, b), (2, 2));
    recast(&mut g, breaker);
    assert_eq!(stats(&g, breaker), (2, 1));
}

#[test]
fn embercleave_counts_current_attackers_and_fervent_champion_reduces_only_its_own_equip_cost() {
    let mut g = scenario(P0);
    let champion = put(&mut g, P0, "Fervent Champion", Zone::Hand);
    let knight = put(&mut g, P0, "Raging Redcap", Zone::Battlefield);
    let waiting = put(&mut g, P0, "Raging Redcap", Zone::Battlefield);
    let sword = put(&mut g, P0, "Embercleave", Zone::Hand);
    cast(&mut g, champion, None);
    settle(&mut g);
    assert!(
        g.keywords(champion)
            .contains(Keywords::HASTE.union(Keywords::FIRST_STRIKE))
    );
    g.state.players[0].mana = [0, 0, 0, 2, 0, 2];
    reject(&mut g, Action::AnnounceCast { card: sword });
    attack(&mut g, &[champion, knight]);
    for id in [waiting, champion] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(knight));
    settle(&mut g);
    assert_eq!(stats(&g, knight), (2, 2));
    let mut one_left = g.clone();
    one_left.remove_from_combat(knight, one_left.object_ref(knight));
    reject(&mut one_left, Action::AnnounceCast { card: sword });
    one_left.state.players[0].mana[5] += 1;
    cast_exact(&mut one_left, sword, None, [0, 0, 0, 2, 0, 3]);
    cast_exact(&mut g, sword, None, [0, 0, 0, 2, 0, 2]);
    pass_pair(&mut g);
    aim(&mut g, Target::Card(champion));
    settle(&mut g);
    assert_eq!(stats(&g, champion), (2, 2));
    assert!(
        g.keywords(champion)
            .contains(Keywords::TRAMPLE.union(Keywords::DOUBLE_STRIKE))
    );
    reject(&mut g, activate(sword, 0));
    g.state.step = Step::Main2;
    g.state.players[0].mana = [0, 0, 0, 0, 0, 3];
    equip(&mut g, sword, waiting, 3);
    assert_eq!(stats(&g, champion), (1, 1));
    assert_eq!(g.state.players[0].mana, [0; 6]);
    equip(&mut g, sword, champion, 0);
    assert_eq!(stats(&g, waiting), (1, 2));
    assert_eq!(stats(&g, champion), (2, 2));
}

#[test]
fn embereth_paladin_enters_ready_to_attack_and_only_three_red_add_a_counter() {
    for red in [2, 3] {
        let mut g = scenario(P0);
        let paladin = put(&mut g, P0, "Embereth Paladin", Zone::Hand);
        cast_exact(&mut g, paladin, None, [0, 0, 0, red, 0, 4 - red]);
        settle(&mut g);
        let plus = i128::from(red == 3);
        assert_eq!(stats(&g, paladin), (4 + plus, 1 + plus));
        assert_eq!(g.counter_count(paladin, CounterKind::PlusOne), plus as u64);
        attack(&mut g, &[paladin]);
    }
}

#[test]
fn ferocity_tracks_nonhuman_attackers_live_including_leaving_combat() {
    let mut g = scenario(P0);
    let enchantment = put(&mut g, P0, "Ferocity of the Wilds", Zone::Hand);
    cast(&mut g, enchantment, None);
    settle(&mut g);
    let others = ["Knight of Grace", "Three Tree Mascot"]
        .map(|name| put(&mut g, P0, name, Zone::Battlefield));
    let giant = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, giant), (3, 3));
    attack(&mut g, &[others[0], others[1], giant]);
    for id in others {
        assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
    }
    assert!(g.keywords(giant).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&g, giant), (4, 3));
    g.remove_from_combat(giant, g.object_ref(giant));
    assert_eq!(stats(&g, giant), (3, 3));
    assert!(!g.keywords(giant).contains(Keywords::TRAMPLE));
}

#[test]
fn fires_respects_flashback_as_an_alternative_and_still_requires_thrills_discard() {
    let mut g = scenario(P0);
    for _ in 0..2 {
        put(&mut g, P0, "Forest", Zone::Battlefield);
    }
    let fires = put(&mut g, P0, "Fires of Invention", Zone::Battlefield);
    let flash = put(&mut g, P0, "Think Twice", Zone::Graveyard);
    let thrill = put(&mut g, P0, "Thrill of Possibility", Zone::Hand);
    let free = |card| Action::AnnounceFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut g, free(flash));
    reject(&mut g, free(thrill));
    let spare = put(&mut g, P0, "Island", Zone::Hand);
    let expensive = put(&mut g, P0, "Hill Giant", Zone::Hand);
    reject(&mut g, free(expensive));
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: expensive })
    );
    let mut off_turn = g.clone();
    off_turn.state.active = P1;
    reject(&mut off_turn, free(thrill));
    reject(&mut off_turn, Action::AnnounceCast { card: thrill });
    branch(&mut g, free(thrill));
    assert!(g.observe(P1).additional_cost.is_none());
    additional(&mut g, &[spare]);
    assert_eq!(g.object_view(spare).zone, Zone::Graveyard);
    assert_eq!(g.state.stack.last().unwrap().cast.unwrap().payment, [0; 6]);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
    branch(&mut g, Action::AnnounceFlashback { card: flash });
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 1, 0, 0, 0, 2],
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    assert_eq!(g.object_view(flash).zone, Zone::Exile);
    assert!(g.observe(P0).casting_prohibited);
    reject(&mut g, Action::AnnounceCast { card: expensive });
    g.move_object(fires, Zone::Graveyard);
    cast(&mut g, expensive, None);
    settle(&mut g);
    assert!(g.on_battlefield(expensive));
}

#[test]
fn fling_uses_the_sacrificed_creatures_last_power_and_fizzles_against_that_same_target() {
    let mut g = scenario(P0);
    let fling = put(&mut g, P0, "Fling", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: fling });
    let body = put(&mut g, P0, "Weaselback Redcap", Zone::Battlefield);
    for want in [3, 5] {
        branch(&mut g, activate(body, 0));
        branch(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, 1],
            },
        );
        settle(&mut g);
        assert_eq!(stats(&g, body), (want, 1));
    }
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert_eq!(stats(&expired, body), (1, 1));
    for same in [false, true] {
        let mut child = g.clone();
        branch(&mut child, Action::AnnounceCast { card: fling });
        aim(
            &mut child,
            if same {
                Target::Card(body)
            } else {
                Target::Player(P1)
            },
        );
        additional(&mut child, &[body]);
        assert_eq!(child.object_view(body).zone, Zone::Graveyard);
        assert_eq!(life(&child), [20, 20]);
        settle(&mut child);
        assert_eq!(life(&child), if same { [20, 20] } else { [20, 15] });
    }
}

#[test]
fn feat_grants_seven_red_and_only_one_further_cast_even_if_countered() {
    let mut g = scenario(P0);
    let prior = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, prior, Some(Target::Player(P1)));
    settle(&mut g);
    let feat = put(&mut g, P0, "Irencrag Feat", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 3, 0, 1];
    cast(&mut g, feat, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 7, 0, 0]);
    let [one, two] = [(); 2].map(|_| put(&mut g, P0, "Shock", Zone::Hand));
    let counter = put(&mut g, P1, "Negate", Zone::Hand);
    cast(&mut g, one, Some(Target::Player(P1)));
    act(&mut g, Action::Pass);
    cast(&mut g, counter, Some(Target::Spell(one)));
    settle(&mut g);
    assert_eq!(life(&g), [20, 18]);
    reject(&mut g, Action::AnnounceCast { card: two });
    let cap = put(&mut g, P0, "Weaselback Redcap", Zone::Battlefield);
    branch(&mut g, activate(cap, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, cap), (3, 1));
    g.finish_cleanup();
    assert!(!g.observe(P0).casting_prohibited);
}

#[test]
fn joust_checks_knighthood_live_and_only_fights_with_both_creatures_still_present() {
    for knight in [false, true] {
        let mut g = scenario(P1);
        let ally = put(
            &mut g,
            P1,
            if knight {
                "Locthwain Paladin"
            } else {
                "Hill Giant"
            },
            Zone::Battlefield,
        );
        let foe = put(&mut g, P0, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut g, P1, "Joust", Zone::Hand);
        branch(&mut g, Action::AnnounceCast { card: spell });
        reject(&mut g, target(foe));
        act(&mut g, target(ally));
        reject(&mut g, target(ally));
        aim(&mut g, Target::Card(foe));
        pay(&mut g);
        let mut stale = g.clone();
        stale.move_object(foe, Zone::Hand);
        settle(&mut stale);
        let expected = if knight { (5, 3) } else { (3, 3) };
        assert_eq!(stats(&stale, ally), expected);
        assert_eq!(stale.object_view(ally).damage, 0);
        settle(&mut g);
        assert_eq!(stats(&g, ally), expected);
        assert_eq!(g.object_view(ally).damage, 2);
        assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    }
}

#[test]
fn haggle_can_decline_but_the_merchants_activation_requires_a_discard_as_payment() {
    let mut g = scenario(P0);
    let merchant = put(&mut g, P0, "Merchant of the Vale", Zone::Hand);
    let spare = put(&mut g, P0, "Forest", Zone::Hand);
    adventure(&mut g, merchant, None);
    pass_pair(&mut g);
    let mut skip = g.clone();
    branch(&mut skip, Action::DeclineEffectPayment);
    settle(&mut skip);
    assert_eq!(skip.object_view(spare).zone, Zone::Hand);
    assert_eq!(skip.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(skip.object_view(merchant).zone, Zone::Exile);
    branch(&mut g, Action::Discard { card: spare });
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    settle(&mut g);
    assert_eq!(g.object_view(spare).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    recast(&mut g, merchant);
    let drawn = g
        .observe(P0)
        .objects
        .into_iter()
        .find(|o| o.zone == Zone::Hand)
        .unwrap()
        .id;
    branch(&mut g, activate(merchant, 0));
    additional(&mut g, &[drawn]);
    assert_eq!(g.object_view(drawn).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}

#[test]
fn errant_gives_another_attacking_knight_menace_and_redcap_hits_in_both_damage_steps() {
    let mut g = scenario(P1);
    let ogre = put(&mut g, P1, "Ogre Errant", Zone::Battlefield);
    let redcap = put(&mut g, P1, "Raging Redcap", Zone::Battlefield);
    let back = put(&mut g, P1, "Raging Redcap", Zone::Battlefield);
    let nonknight = put(&mut g, P1, "Grizzly Bears", Zone::Battlefield);
    attack(&mut g, &[redcap, ogre, nonknight]);
    for id in [ogre, back, nonknight] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(redcap));
    settle(&mut g);
    assert!(
        g.keywords(redcap)
            .contains(Keywords::MENACE.union(Keywords::DOUBLE_STRIKE))
    );
    unblocked(&mut g);
    assert_eq!(life(&g), [19, 20]);
    pass_pair(&mut g);
    assert_eq!(life(&g), [13, 20]);
    g.finish_cleanup();
    assert!(!g.keywords(redcap).contains(Keywords::MENACE));
}

#[test]
fn opportunistic_dragon_captures_only_an_opposing_human_or_artifact_until_it_leaves() {
    let mut g = scenario(P0);
    let dragon = put(&mut g, P0, "Opportunistic Dragon", Zone::Hand);
    let enemy =
        ["Knight of Grace", "Gingerbrute"].map(|name| put(&mut g, P1, name, Zone::Battlefield));
    let other = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let own = put(&mut g, P0, "Crystal Slipper", Zone::Battlefield);
    cast(&mut g, dragon, None);
    pass_pair(&mut g);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    for id in [other, own] {
        reject(&mut g, target(id));
    }
    for (id, keyword) in enemy
        .into_iter()
        .zip([Keywords::FIRST_STRIKE, Keywords::HASTE])
    {
        let mut child = g.clone();
        branch(&mut child, target(id));
        settle(&mut child);
        assert_eq!(child.object_view(id).controller, P0);
        assert!(!child.keywords(id).contains(keyword));
        assert!(child.combat_restricted(id, true) && child.combat_restricted(id, false));
        child.move_object(dragon, Zone::Hand);
        assert_eq!(child.object_view(id).controller, P1);
        assert!(child.keywords(id).contains(keyword));
        assert!(!child.combat_restricted(id, true) && !child.combat_restricted(id, false));
    }
}

#[test]
fn melee_only_sacrifices_a_land_for_nonred_permanents_that_actually_took_damage() {
    for (name, shield, pay_land) in [
        ("Grizzly Bears", false, true),
        ("Ajani, Caller of the Pride", false, true),
        ("Bloodtithe Harvester", false, false),
        ("Grizzly Bears", true, false),
    ] {
        let mut g = scenario(P1);
        let victim = put(&mut g, P0, name, Zone::Battlefield);
        if name.starts_with("Ajani") {
            g.add_counter(victim, CounterKind::Loyalty, 4);
        }
        if shield {
            g.add_counter(victim, CounterKind::Shield, 1);
        }
        let land = put(&mut g, P1, "Mountain", Zone::Battlefield);
        let other = put(&mut g, P0, "Forest", Zone::Battlefield);
        let melee = put(&mut g, P1, "Redcap Melee", Zone::Hand);
        cast(&mut g, melee, Some(Target::Card(victim)));
        pass_pair(&mut g);
        if pay_land {
            let object = g.object_ref(other);
            reject(&mut g, Action::Sacrifice { object });
            let object = g.object_ref(land);
            branch(&mut g, Action::Sacrifice { object });
        }
        settle(&mut g);
        assert_eq!(g.on_battlefield(victim), shield, "{name}");
        assert_eq!(g.on_battlefield(land), !pay_land, "{name}");
    }
}

#[test]
fn raiders_can_tap_a_summoning_sick_nonhuman_but_not_a_human_or_an_opposing_creature() {
    let mut g = scenario(P0);
    let source = put(&mut g, P0, "Redcap Raiders", Zone::Battlefield);
    let human = put(&mut g, P0, "Knight of Grace", Zone::Battlefield);
    let enemy = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let helper = put(&mut g, P0, "Bear Cub", Zone::Battlefield);
    g.state.objects[helper as usize].summoning_sick = true;
    attack(&mut g, &[source]);
    pass_pair(&mut g);
    let mut skip = g.clone();
    branch(&mut skip, Action::DeclineResolutionMana);
    settle(&mut skip);
    assert_eq!(stats(&skip, source), (3, 2));
    for invalid in [source, human, enemy] {
        let object = g.object_ref(invalid);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    let object = g.object_ref(helper);
    branch(&mut g, Action::ChooseAdditionalCost { object });
    branch(&mut g, Action::PayResolutionMana { payment: [0; 6] });
    settle(&mut g);
    assert!(g.object_view(helper).tapped);
    assert_eq!(stats(&g, source), (4, 3));
    assert!(g.keywords(source).contains(Keywords::TRAMPLE));
    g.finish_cleanup();
    assert_eq!(stats(&g, source), (3, 2));
    assert!(!g.keywords(source).contains(Keywords::TRAMPLE));
}

#[test]
fn boulder_rush_only_increases_power_and_rimrock_cannot_block() {
    let mut g = scenario(P0);
    let knight = put(&mut g, P0, "Rimrock Knight", Zone::Hand);
    let attacker = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    adventure(&mut g, knight, Some(Target::Card(attacker)));
    settle(&mut g);
    assert_eq!(stats(&g, attacker), (5, 3));
    recast(&mut g, knight);
    g.finish_cleanup();
    assert_eq!(stats(&g, attacker), (3, 3));
    g.state.active = P1;
    g.state.priority = P1;
    attack(&mut g, &[attacker]);
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: knight,
        },
    );
}

#[test]
fn robber_rechecks_hands_and_allows_casting_the_exact_stolen_card_in_any_color() {
    let mut g = scenario(P0);
    let robber = put(&mut g, P0, "Robber of the Rich", Zone::Hand);
    let top = put(&mut g, P1, "Shock", Zone::Library);
    cast(&mut g, robber, None);
    settle(&mut g);
    assert!(
        g.keywords(robber)
            .contains(Keywords::HASTE.union(Keywords::REACH))
    );
    let mut equal = g.clone();
    attack(&mut equal, &[robber]);
    assert!(equal.state.stack.is_empty());
    let spare = put(&mut g, P1, "Forest", Zone::Hand);
    attack(&mut g, &[robber]);
    let mut reply = g.clone();
    reply.move_object(spare, Zone::Graveyard);
    settle(&mut reply);
    assert_eq!(reply.object_view(top).zone, Zone::Library);
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    g.move_object(robber, Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 0];
    branch(&mut g, Action::AnnounceExile { card: top });
    aim(&mut g, Target::Player(P1));
    branch(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    settle(&mut g);
    assert_eq!(life(&g), [20, 18]);
    assert_eq!(g.object_view(top).zone, Zone::Graveyard);
    assert_eq!(g.object_view(top).owner, P1);
}

#[test]
fn dragonfire_replaces_death_now_or_later_and_ends_at_cleanup() {
    let mut g = scenario(P0);
    let card = put(&mut g, P0, "Scorching Dragonfire", Zone::Hand);
    let victim = put(&mut g, P1, "Hill Giant", Zone::Battlefield);
    let mut now = g.clone();
    cast(&mut now, card, Some(Target::Card(victim)));
    settle(&mut now);
    assert_eq!(now.object_view(victim).zone, Zone::Exile);
    g.add_counter(victim, CounterKind::PlusOne, 1);
    cast(&mut g, card, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(g.object_view(victim).damage, 3);
    let mut expired = g.clone();
    expired.finish_cleanup();
    expired.move_object(victim, Zone::Graveyard);
    assert_eq!(expired.object_view(victim).zone, Zone::Graveyard);
    let shock = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
}

#[test]
fn red_adamant_distinguishes_extra_damage_to_a_controller_from_replacement_damage() {
    for red in [2, 3] {
        let mut g = scenario(P0);
        let stolen = put(&mut g, P0, "Hill Giant", Zone::Battlefield);
        g.record_control(g.object_ref(stolen), P1, None);
        let barrage = put(&mut g, P0, "Searing Barrage", Zone::Hand);
        cast_exact(
            &mut g,
            barrage,
            Some(Target::Card(stolen)),
            [0, 0, 0, red, 0, 5 - red],
        );
        settle(&mut g);
        assert_eq!(g.object_view(stolen).zone, Zone::Graveyard);
        assert_eq!(life(&g), if red == 3 { [20, 17] } else { [20, 20] });
        let fire = put(&mut g, P0, "Slaying Fire", Zone::Hand);
        cast_exact(
            &mut g,
            fire,
            Some(Target::Player(P0)),
            [0, 0, 0, red, 0, 3 - red],
        );
        settle(&mut g);
        assert_eq!(life(&g), if red == 3 { [16, 17] } else { [17, 20] });
    }
}

#[test]
fn the_seven_dwarf_deck_limit_and_bonus_use_the_exact_card_name() {
    let dwarf = Card::from_name("Seven Dwarves").unwrap();
    assert_eq!(dwarf.info().deck_limit, Some(7));
    for count in [7, 8] {
        let mut deck = vec![dwarf; count];
        deck.resize(60, Card::Forest);
        let game = Game::new(Config {
            decks: [deck, vec![Card::Forest; 60]],
            seed: 71,
            starting_player: P0,
            deck_rules: DeckRules::Constructed,
        });
        assert_eq!(game.is_ok(), count == 7);
    }
    let mut g = scenario(P0);
    let [a, b, c] = [(); 3].map(|_| spawn(&mut g, P0, dwarf, Zone::Battlefield));
    let enemy = spawn(&mut g, P1, dwarf, Zone::Battlefield);
    put(&mut g, P0, "Rimrock Knight", Zone::Battlefield);
    assert_eq!(stats(&g, enemy), (2, 2));
    for id in [a, b, c] {
        assert_eq!(stats(&g, id), (4, 4));
    }
    g.move_object(b, Zone::Graveyard);
    for id in [a, c] {
        assert_eq!(stats(&g, id), (3, 3));
    }
}

#[test]
fn skullknocker_replaces_only_a_successful_random_discard_and_preserves_the_branch_rng() {
    for empty in [false, true] {
        let mut g = scenario(P1);
        let ogre = put(&mut g, P1, "Skullknocker Ogre", Zone::Battlefield);
        let cards = if empty {
            vec![]
        } else {
            ["Island", "Mountain"]
                .map(|name| put(&mut g, P0, name, Zone::Hand))
                .to_vec()
        };
        let top = put(&mut g, P0, "Shock", Zone::Library);
        attack(&mut g, &[ogre]);
        unblocked(&mut g);
        assert_eq!(life(&g), [16, 20]);
        let rng = g.state.rng;
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        settle(&mut g);
        assert_eq!(g.state.rng != rng, !empty);
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if empty { 0 } else { 1 }
        );
        assert_eq!(
            g.object_view(top).zone,
            if empty { Zone::Library } else { Zone::Hand }
        );
        assert_eq!(
            cards
                .iter()
                .filter(|&&id| g.object_view(id).zone == Zone::Graveyard)
                .count(),
            usize::from(!empty)
        );
        assert!(!g.observe(P1).known_hand.contains(&g.object_ref(top)));
    }
}

#[test]
fn stroke_declares_seven_damage_before_payment_and_torbran_only_increases_opposing_hits() {
    let mut g = scenario(P0);
    put(&mut g, P0, "Torbran, Thane of Red Fell", Zone::Battlefield);
    let walker = put(&mut g, P1, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 10);
    let spell = put(&mut g, P0, "Sundering Stroke", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::FinishTargets);
    for target in [Target::Player(P0), Target::Player(P1), Target::Card(walker)] {
        act(&mut g, Action::ChooseTarget { target });
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
    for amount in [2, 3, 2] {
        branch(&mut g, Action::AllocateTargetAmount { amount });
    }
    for red in [6, 7] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::PayCosts {
                payment: [0, 0, 0, red, 0, 7 - red],
            },
        );
        settle(&mut child);
        assert_eq!(life(&child), if red == 7 { [13, 11] } else { [18, 15] });
        assert_eq!(
            child.counter_count(walker, CounterKind::Loyalty),
            if red == 7 { 1 } else { 6 }
        );
    }
}

#[test]
fn syr_carah_exiles_for_either_player_hit_and_play_permission_expires_at_cleanup() {
    let mut g = scenario(P0);
    let knight = put(&mut g, P0, "Syr Carah, the Bold", Zone::Battlefield);
    let top = put(&mut g, P0, "Mountain", Zone::Library);
    let mut paired = g.clone();
    let second = put(&mut paired, P0, "Swamp", Zone::Library);
    let stroke = put(&mut paired, P0, "Sundering Stroke", Zone::Hand);
    act(&mut paired, Action::AnnounceCast { card: stroke });
    for player in [P0, P1] {
        act(
            &mut paired,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
    }
    act(&mut paired, Action::FinishTargets);
    for amount in [1, 6] {
        act(&mut paired, Action::AllocateTargetAmount { amount });
    }
    act(
        &mut paired,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 6],
        },
    );
    pass_pair(&mut paired);
    order(&mut paired);
    assert_eq!(paired.state.stack.len(), 2);
    settle(&mut paired);
    for id in [top, second] {
        assert_eq!(paired.object_view(id).zone, Zone::Exile);
    }
    branch(&mut g, activate(knight, 0));
    aim(&mut g, Target::Player(P1));
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    settle(&mut g);
    assert_eq!(life(&g), [20, 19]);
    assert!(g.object_view(knight).tapped);
    assert_eq!(g.object_view(top).zone, Zone::Exile);
    branch(&mut g, Action::PlayLand { card: top });
    let exiled = put(&mut g, P0, "Shock", Zone::Library);
    let spell = put(&mut g, P0, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(P0)));
    settle(&mut g);
    assert_eq!(life(&g), [18, 19]);
    assert_eq!(g.object_view(exiled).zone, Zone::Exile);
    let mut later = g.clone();
    later.finish_cleanup();
    later.state.priority = P0;
    later.state.players[0].mana = [0, 0, 0, 1, 0, 0];
    reject(&mut later, Action::AnnounceExile { card: exiled });
    branch(&mut g, Action::AnnounceExile { card: exiled });
    aim(&mut g, Target::Card(knight));
    pay(&mut g);
    let size = g.state.players[0].library.len();
    settle(&mut g);
    assert_eq!(g.object_view(knight).damage, 2);
    assert_eq!(g.state.players[0].library.len(), size);
}

#[test]
fn konrad_counts_the_fizzled_adventure_card_separately_from_the_creature_the_copy_kills() {
    for hush in [false, true] {
        let mut g = scenario(P0);
        put(&mut g, P0, "Syr Konrad, the Grim", Zone::Battlefield);
        put(&mut g, P0, "Lucky Clover", Zone::Battlefield);
        if hush {
            put(&mut g, P1, "Hushbringer", Zone::Battlefield);
        }
        let victim = put(&mut g, P1, "Bear Cub", Zone::Battlefield);
        let giant = put(&mut g, P0, "Bonecrusher Giant", Zone::Hand);
        adventure(&mut g, giant, Some(Target::Card(victim)));
        pass_pair(&mut g);
        branch(&mut g, Action::FinishStackTargets);
        assert!(g.state.stack.last().unwrap().is_copy);
        pass_pair(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(g.object_view(giant).zone, Zone::Stack);
        assert_eq!(g.state.stack.len(), if hush { 1 } else { 2 });
        for seat in [P0, P1] {
            assert!(g.observe(seat).adventures.is_empty());
        }
        if !hush {
            pass_pair(&mut g);
        }
        let before = if hush { 20 } else { 19 };
        assert_eq!(life(&g), [20, before]);
        // Hushbringer stops triggers caused by the Bear's death. The original
        // Adventure arrives from the stack as a creature card in either case.
        pass_pair(&mut g);
        assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        assert_eq!(life(&g), [20, before - 1]);
        reject(&mut g, Action::AnnounceExile { card: giant });
    }
}

#[test]
fn free_casts_preserve_floating_red_mana_without_activating_either_adamant_clause() {
    let mut g = scenario(P0);
    put(&mut g, P0, "Fires of Invention", Zone::Battlefield);
    for _ in 0..4 {
        put(&mut g, P0, "Mountain", Zone::Battlefield);
    }
    let fire = put(&mut g, P0, "Slaying Fire", Zone::Hand);
    let body = put(&mut g, P0, "Embereth Paladin", Zone::Hand);
    let red = [0, 0, 0, 7, 0, 0];
    g.state.players[0].mana = red;
    for card in [fire, body] {
        branch(
            &mut g,
            Action::AnnounceFree {
                card,
                face: CastFace::Normal,
                flash_surcharge: false,
            },
        );
        if card == fire {
            aim(&mut g, Target::Player(P1));
        }
        branch(&mut g, Action::PayCosts { payment: [0; 6] });
        assert_eq!(g.state.players[0].mana, red);
        settle(&mut g);
    }
    assert_eq!(life(&g), [20, 17]);
    assert_eq!(g.counter_count(body, CounterKind::PlusOne), 0);
    assert_eq!(stats(&g, body), (4, 1));
    assert!(g.observe(P0).casting_prohibited);
}
