use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn finish_targets(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
fn finish_library(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(g, Action::FinishLibrarySelection);
    }
}
fn play(g: &mut Game, p: Player, name: &str, target: Option<Target>) -> CardId {
    let spell = put(g, p, name, Zone::Hand);
    cast(g, spell, target);
    spell
}
fn alt(g: &mut Game, card: CardId) {
    act(
        g,
        Action::AnnounceCleave {
            card,
            face: CastFace::Normal,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
}
fn on_board(g: &Game, p: Player, name: &str) -> usize {
    let card = Card::from_name(name).unwrap();
    g.state
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.controller == p && o.card == card)
        .count()
}

#[test]
fn defenders_gain_attack_permission_only_from_their_own_enchantment_and_spirits_block_only_fliers()
{
    let p = Player::P0;
    let mut g = scenario(p);
    let defender = put(&mut g, p, "Steelclad Spirit", Zone::Battlefield);
    let flier = put(&mut g, p, "Stormchaser Drake", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Wanderlight Spirit", Zone::Battlefield);
    assert_eq!(stats(&g, defender), (3, 3));
    assert!(g.keywords(defender).contains(Keywords::DEFENDER));
    assert!(
        g.keywords(flier).contains(Keywords::FLYING)
            && g.keywords(blocker).contains(Keywords::FLYING)
    );
    for owner in [p.other(), p] {
        let enchant = put(&mut g, owner, "Doubling Season", Zone::Hand);
        g.move_object(enchant, Zone::Battlefield);
        g.prepare_triggers();
        settle(&mut g);
        let mut attacks = g.clone();
        attacks.state.step = Step::Attackers;
        attacks.state.pending = Pending::Attackers;
        if owner != p {
            reject(&mut attacks, Action::Attack { card: defender });
            continue;
        }
        act(&mut attacks, Action::Attack { card: defender });
        act(&mut attacks, Action::Attack { card: flier });
        act(&mut attacks, Action::FinishAttackers);
        for _ in 0..6 {
            if matches!(attacks.state.pending, Pending::Blockers) {
                break;
            }
            act(&mut attacks, Action::Pass);
        }
        reject(
            &mut attacks,
            Action::Block {
                blocker,
                attacker: defender,
            },
        );
        act(
            &mut attacks,
            Action::Block {
                blocker,
                attacker: flier,
            },
        );
    }
    g.finish_cleanup();
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    reject(&mut g, Action::Attack { card: defender });
}

#[test]
fn the_wizard_observes_the_first_noncreature_spell_and_the_drake_only_its_controllers_targeting_spell()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let drake = put(&mut g, p, "Stormchaser Drake", Zone::Battlefield);
    put(&mut g, p, "Whispering Wizard", Zone::Battlefield);
    play(&mut g, p, "Hill Giant", None);
    settle(&mut g);
    assert_eq!(on_board(&g, p, "@token/spirit_1_1_white_flying"), 0);
    play(&mut g, p, "Adamant Will", Some(Target::Card(drake)));
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(on_board(&g, p, "@token/spirit_1_1_white_flying"), 1);
    play(&mut g, p, "Adamant Will", Some(Target::Card(drake)));
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(on_board(&g, p, "@token/spirit_1_1_white_flying"), 1);
    act(&mut g, Action::Pass);
    play(&mut g, p.other(), "Adamant Will", Some(Target::Card(drake)));
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
}

#[test]
fn syphon_counters_a_creature_or_planeswalker_and_makes_blood_only_if_it_resolves() {
    let p = Player::P0;
    for name in [
        "Hill Giant",
        "Ajani, Caller of the Pride",
        "Koma, World-Eater",
        "Divination",
    ] {
        let mut g = scenario(p);
        let target = play(&mut g, p, name, None);
        let spell = put(&mut g, p, "Syphon Essence", Zone::Hand);
        if name == "Divination" {
            reject(&mut g, Action::AnnounceCast { card: spell });
            continue;
        }
        cast(&mut g, spell, Some(Target::Spell(target)));
        let mut fizzled = g.clone();
        if name != "Koma, World-Eater" {
            play(&mut fizzled, p, "Cancel", Some(Target::Spell(target)));
            settle(&mut fizzled);
            assert_eq!(on_board(&fizzled, p, "@token/blood"), 0);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(target).zone,
            if name == "Koma, World-Eater" {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(on_board(&g, p, "@token/blood"), 1);
    }
}

#[test]
fn thirst_draws_before_the_private_basic_land_or_two_card_discard_choice() {
    let p = Player::P0;
    let mut g = scenario(p);
    let nonbasic = put(&mut g, p, "Dreamroot Cascade", Zone::Hand);
    let basic = put(&mut g, p, "Island", Zone::Library);
    play(&mut g, p, "Thirst for Discovery", None);
    pair(&mut g);
    assert_eq!(g.hand_count(p), 4);
    assert!(g.observe(p.other()).effect_choice.is_none());
    reject(&mut g, Action::Discard { card: nonbasic });
    let mut two = g.clone();
    act(&mut two, Action::DeclineEffectPayment);
    act(&mut two, Action::Discard { card: nonbasic });
    act(&mut two, Action::Discard { card: basic });
    settle(&mut two);
    assert_eq!(two.hand_count(p), 2);
    act(&mut g, Action::Discard { card: basic });
    settle(&mut g);
    assert_eq!(g.hand_count(p), 3);
    assert_eq!(g.object_view(basic).zone, Zone::Graveyard);
}

#[test]
fn winged_portent_samples_flying_or_all_controlled_creatures_at_resolution() {
    let p = Player::P1;
    for cleaved in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Stormchaser Drake", Zone::Battlefield);
        put(&mut g, p.other(), "Stormchaser Drake", Zone::Battlefield);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let departing = put(&mut g, p, "Wanderlight Spirit", Zone::Battlefield);
        let id = put(&mut g, p, "Winged Portent", Zone::Hand);
        g.state.players[p.index()].mana = if cleaved {
            [0, 1, 0, 0, 1, 4]
        } else {
            [0, 2, 0, 0, 0, 1]
        };
        if cleaved {
            alt(&mut g, id);
            pay(&mut g);
        } else {
            cast(&mut g, id, None);
        }
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        g.move_object(departing, Zone::Exile);
        settle(&mut g);
        assert_eq!(g.hand_count(p), if cleaved { 2 } else { 1 });
    }
}

#[test]
fn wash_away_checks_the_cast_origin_and_cleave_can_counter_a_spell_from_hand() {
    let p = Player::P1;
    for from_hand in [true, false] {
        let mut g = scenario(p);
        let id = put(
            &mut g,
            p,
            "Divination",
            if from_hand {
                Zone::Hand
            } else {
                Zone::Graveyard
            },
        );
        if !from_hand {
            g.grant_graveyard_permission(p, g.object_ref(id), GraveyardCastKind::FlashbackZero);
            act(
                &mut g,
                Action::AnnounceGrantedZeroFlashback {
                    card: id,
                    flash_surcharge: false,
                },
            );
            pay(&mut g);
        } else {
            cast(&mut g, id, None);
        }
        let wash = put(&mut g, p, "Wash Away", Zone::Hand);
        if from_hand {
            reject(&mut g, Action::AnnounceCast { card: wash });
            alt(&mut g, wash);
        } else {
            act(&mut g, Action::AnnounceCast { card: wash });
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Spell(id),
            },
        );
        finish_targets(&mut g);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(
            g.object_view(id).zone,
            if from_hand {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
        assert_eq!(g.hand_count(p), 0);
    }
}

#[test]
fn stitched_assistant_can_exploit_itself_and_scry_to_bottom_before_drawing() {
    let p = Player::P0;
    let mut g = scenario(p);
    let next = put(&mut g, p, "Shock", Zone::Library);
    let top = put(&mut g, p, "Island", Zone::Library);
    let c = play(&mut g, p, "Stitched Assistant", None);
    pair(&mut g);
    pair(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::DeclineEffectPayment);
    settle(&mut skip);
    assert_eq!(skip.hand_count(p), 0);
    let object = g.object_ref(c);
    act(&mut g, Action::Sacrifice { object });
    pair(&mut g);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.object_view(c).zone, Zone::Graveyard);
    assert_eq!(g.object_view(next).zone, Zone::Hand);
    assert_eq!(g.state.players[p.index()].library.first(), Some(&top));
}

#[test]
fn witness_shuffles_only_the_chosen_players_cards_then_privately_selects_from_the_casters_library()
{
    let p = Player::P0;
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Shock", Zone::Graveyard);
    let theirs = put(&mut g, p.other(), "Island", Zone::Graveyard);
    let top: Vec<_> = ["Hill Giant", "Shock", "Island", "Swamp"]
        .into_iter()
        .map(|s| put(&mut g, p, s, Zone::Library))
        .collect();
    let id = put(&mut g, p, "Witness the Future", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: id });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(mine),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(theirs),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    pair(&mut g);
    assert_eq!(g.object_view(mine).zone, Zone::Graveyard);
    assert_eq!(g.object_view(theirs).zone, Zone::Library);
    reject(&mut g, Action::FinishLibrarySelection);
    act(&mut g, Action::SelectLibrary { card: top[0] });
    finish_library(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(top[0]).zone, Zone::Hand);
    let bottom = &g.state.players[p.index()].library[..3];
    assert!(top[1..].iter().all(|id| bottom.contains(id)));
}

#[test]
fn the_throng_may_search_for_its_own_name_after_dying_and_reveals_only_the_selected_card() {
    let p = Player::P1;
    let mut g = scenario(p);
    let c = put(&mut g, p, "Wretched Throng", Zone::Battlefield);
    let wrong = put(&mut g, p, "Hill Giant", Zone::Library);
    let matching = put(&mut g, p, "Wretched Throng", Zone::Library);
    g.move_object(c, Zone::Graveyard);
    g.prepare_triggers();
    pair(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::ChooseOptional { accept: false });
    settle(&mut skip);
    assert_eq!(skip.top_library_card(p), Some(matching));
    act(&mut g, Action::ChooseOptional { accept: true });
    assert!(g.observe(p.other()).search_choice.is_none());
    reject(&mut g, Action::ChooseSearch { card: wrong });
    act(&mut g, Action::ChooseSearch { card: matching });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_eq!(g.object_view(matching).zone, Zone::Hand);
    assert!(
        g.observe(p.other())
            .known_hand
            .contains(&g.object_ref(matching))
    );
}

#[test]
fn archghoul_offers_zombies_for_hand_and_all_unselected_cards_for_the_graveyard() {
    let p = Player::P1;
    for (name, select, grave) in [
        ("Wretched Throng", true, false),
        ("Wretched Throng", false, true),
        ("Hill Giant", false, false),
    ] {
        let mut g = scenario(p);
        let cleric = put(&mut g, p, "Archghoul of Thraben", Zone::Battlefield);
        let zombie = put(&mut g, p, "Mindleech Ghoul", Zone::Battlefield);
        let top = put(&mut g, p, name, Zone::Library);
        let victim = if select { cleric } else { zombie };
        g.move_object(victim, Zone::Graveyard);
        g.prepare_triggers();
        pair(&mut g);
        if select {
            act(&mut g, Action::SelectLibrary { card: top });
        } else {
            if name == "Hill Giant" {
                reject(&mut g, Action::SelectLibrary { card: top });
            }
            if g.legal_actions().contains(&Action::FinishLibrarySelection)
                && !g
                    .legal_actions()
                    .contains(&Action::OrderLibraryBottom { card: top })
            {
                act(&mut g, Action::FinishLibrarySelection);
            }
            if grave {
                act(&mut g, Action::OrderLibraryBottom { card: top });
            }
        }
        finish_library(&mut g);
        settle(&mut g);
        assert_eq!(
            g.object_view(top).zone,
            if select {
                Zone::Hand
            } else if grave {
                Zone::Graveyard
            } else {
                Zone::Library
            }
        );
        if select {
            assert!(g.observe(p.other()).known_hand.contains(&g.object_ref(top)));
        }
    }
}

#[test]
fn aim_for_the_head_has_independent_modes_and_the_opponent_chooses_their_exiles() {
    let p = Player::P0;
    for mode in 0..=1 {
        let mut g = scenario(p);
        let zombie = put(&mut g, p, "Mindleech Ghoul", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let choices: Vec<_> = ["Island", "Forest", "Shock"]
            .into_iter()
            .map(|s| put(&mut g, p.other(), s, Zone::Hand))
            .collect();
        let id = put(&mut g, p, "Aim for the Head", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: id });
        act(&mut g, Action::ChooseMode { mode });
        if mode == 0 {
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(other),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(zombie),
                },
            );
            finish_targets(&mut g);
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(zombie).zone, Zone::Exile);
            assert_eq!(g.hand_count(p.other()), 3);
        } else {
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
            pair(&mut g);
            assert_eq!(g.actor(), Some(p.other()));
            assert!(g.observe(p).effect_choice.is_none());
            for &id in &choices[1..] {
                let object = g.object_ref(id);
                act(&mut g, Action::SelectResolutionExile { object });
            }
            settle(&mut g);
            assert_eq!(g.hand_count(p.other()), 1);
            assert_eq!(g.object_view(choices[0]).zone, Zone::Hand);
            assert!(
                choices[1..]
                    .iter()
                    .all(|&id| g.object_view(id).zone == Zone::Exile)
            );
        }
    }
}

#[test]
fn bleed_dry_replaces_a_later_death_and_a_fountain_sacrifices_for_up_to_two_own_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let c = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(c, CounterKind::PlusOne, 12);
    play(&mut g, p, "Bleed Dry", Some(Target::Card(c)));
    settle(&mut g);
    assert_eq!(stats(&g, c), (2, 2));
    play(&mut g, p, "Shock", Some(Target::Card(c)));
    settle(&mut g);
    assert_eq!(g.object_view(c).zone, Zone::Exile);
    let fountain = play(&mut g, p, "Blood Fountain", None);
    settle(&mut g);
    assert_eq!(on_board(&g, p, "@token/blood"), 1);
    let own = [
        put(&mut g, p, "Hill Giant", Zone::Graveyard),
        put(&mut g, p, "Bear Cub", Zone::Graveyard),
    ];
    let not_own = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    for count in 0..=2 {
        let mut child = g.clone();
        act(
            &mut child,
            Action::AnnounceActivate {
                card: fountain,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(
            &mut child,
            Action::ChooseTarget {
                target: Target::Card(not_own),
            },
        );
        for &id in &own[..count] {
            act(
                &mut child,
                Action::ChooseTarget {
                    target: Target::Card(id),
                },
            );
        }
        finish_targets(&mut child);
        pay(&mut child);
        assert_eq!(child.object_view(fountain).zone, Zone::Graveyard);
        settle(&mut child);
        assert_eq!(child.hand_count(p), count);
        assert_eq!(child.object_view(not_own).zone, Zone::Graveyard);
    }
}
