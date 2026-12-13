use super::*;
use rustmage::{CardName, CastFace, CastMethod, EntryChoiceValue};

#[test]
fn a_named_back_face_is_prohibited_only_for_the_opponent_until_the_casters_next_turn() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let lesson = put(&mut game, p, "Academic Probation", Zone::Hand);
    let ours = put(&mut game, p, "Wandering Archaic", Zone::Hand);
    let theirs = put(&mut game, q, "Wandering Archaic", Zone::Hand);
    for _ in 0..5 {
        put(&mut game, q, "Island", Zone::Battlefield);
    }
    act(&mut game, Action::AnnounceCast { card: lesson });
    act(&mut game, Action::ChooseMode { mode: 0 });
    finish_if_asked(&mut game);
    passes(&mut game);
    let named = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(name).unwrap()),
    };
    reject(&mut game, named("Forest"));
    act(&mut game, named("Explore the Vastlands"));
    settle(&mut game);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceBack { card: ours })
    );
    next_main(&mut game, q);
    reject(&mut game, Action::AnnounceBack { card: theirs });
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceCast { card: theirs })
    );
    next_main(&mut game, p);
    assert!(game.observe(q).prohibited_opponent_cast_names.is_empty());
    next_main(&mut game, q);
    assert!(
        game.legal_actions()
            .contains(&Action::AnnounceBack { card: theirs })
    );
}

#[test]
fn probation_and_detention_both_disable_mana_and_combat_but_have_distinct_end_conditions() {
    let p = Player::P0;
    let q = p.other();
    for name in ["Academic Probation", "Detention Vortex"] {
        let aura = name == "Detention Vortex";
        let mut game = scenario(p);
        let subject = put(&mut game, q, "Llanowar Elves", Zone::Battlefield);
        let attack = put(&mut game, p, "Hill Giant", Zone::Battlefield);
        let other = put(&mut game, q, "Grizzly Bears", Zone::Battlefield);
        let land = put(&mut game, q, "Forest", Zone::Battlefield);
        let lands = [
            land,
            put(&mut game, q, "Island", Zone::Battlefield),
            put(&mut game, q, "Forest", Zone::Battlefield),
        ];
        let source = put(&mut game, p, name, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: source });
        if !aura {
            act(&mut game, Action::ChooseMode { mode: 1 });
        }
        reject(&mut game, target(land));
        act(&mut game, target(subject));
        finish_targets(&mut game);
        settle(&mut game);
        if aura {
            reject(&mut game, activate(source, 0));
        }
        let mut blocking = game.clone();
        reach(&mut blocking, &Action::Attack { card: attack });
        act(&mut blocking, Action::Attack { card: attack });
        act(&mut blocking, Action::FinishAttackers);
        reach(
            &mut blocking,
            &Action::Block {
                blocker: other,
                attacker: attack,
            },
        );
        reject(
            &mut blocking,
            Action::Block {
                blocker: subject,
                attacker: attack,
            },
        );
        next_main(&mut game, q);
        reject(&mut game, Action::TapMana { card: subject });
        let mut attacking = game.clone();
        reach(&mut attacking, &Action::Attack { card: other });
        reject(&mut attacking, Action::Attack { card: subject });
        if aura {
            for card in lands {
                act(&mut game, Action::TapMana { card });
            }
            act(&mut game, activate(source, 0));
            act(
                &mut game,
                Action::PayCosts {
                    payment: [0, 1, 0, 0, 2, 0],
                },
            );
            settle(&mut game);
            assert_eq!(visible(&game, p, source).zone, Zone::Graveyard);
        } else {
            next_main(&mut game, p);
            act(&mut game, Action::Pass);
        }
        assert!(
            game.legal_actions()
                .contains(&Action::TapMana { card: subject })
        );
    }
}

#[test]
fn spellbinder_looks_privately_and_leaves_the_owner_a_taxed_cast_after_it_dies() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let source = put(&mut game, p, "Elite Spellbinder", Zone::Hand);
    let land = put(&mut game, q, "Island", Zone::Hand);
    let spell = put(&mut game, q, "Shock", Zone::Hand);
    let death = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, source, None);
    let opposing = Action::ChooseTarget {
        target: Target::Player(q),
    };
    reach(&mut game, &opposing);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(&mut game, opposing);
    finish_if_asked(&mut game);
    passes(&mut game);
    assert!(
        visible(&game, p, source)
            .keywords
            .contains(Keywords::FLYING)
    );
    assert!(game.observe(q).hand_choice.is_none());
    let looked = game
        .observe(p)
        .hand_choice
        .unwrap()
        .inspected_cards
        .unwrap();
    assert_eq!(looked.len(), 2);
    let reference = |id| looked.iter().find(|o| o.id == id).unwrap().reference;
    reject(
        &mut game,
        Action::ChooseHandCard {
            object: Some(reference(land)),
        },
    );
    let mut no_exile = game.clone();
    act(&mut no_exile, Action::ChooseHandCard { object: None });
    settle(&mut no_exile);
    assert_eq!(visible(&no_exile, q, spell).zone, Zone::Hand);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(reference(spell)),
        },
    );
    settle(&mut game);
    cast(&mut game, death, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(visible(&game, p, source).zone, Zone::Graveyard);
    act(&mut game, Action::Pass);
    choose(
        &mut game,
        |a| matches!(a, Action::AnnounceTaxedExile { object, .. } if object.card == spell),
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    reject(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 2],
        },
    );
    settle(&mut game);
    assert_eq!(game.observe(p).players[p.index()].life, 18);
    assert_eq!(visible(&game, p, spell).zone, Zone::Graveyard);
}

#[test]
fn mavindas_once_per_turn_permission_uses_the_final_targets_and_exiles_the_replayed_spell() {
    let p = Player::P0;
    let q = p.other();
    let mut root = scenario(p);
    let source = put(
        &mut root,
        p,
        "Mavinda, Students' Advocate",
        Zone::Battlefield,
    );
    let own = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut root, q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut root, p, "Shock", Zone::Graveyard);
    let ineligible = put(&mut root, p, "Grizzly Bears", Zone::Graveyard);
    let wrong_owner = put(&mut root, q, "Shock", Zone::Graveyard);
    act(&mut root, activate(source, 0));
    for id in [ineligible, wrong_owner] {
        reject(&mut root, target(id));
    }
    act(&mut root, target(spell));
    finish_if_asked(&mut root);
    settle(&mut root);
    assert!(
        visible(&root, p, source)
            .keywords
            .contains(Keywords::FLYING)
    );
    reject(&mut root, activate(source, 0));
    let record = root.observe(p).paid_graveyard_cast_permissions[0].id;
    let action = Action::AnnounceGraveyardPaid {
        object: visible(&root, p, spell).reference,
        permission: record,
        face: CastFace::Normal,
        method: CastMethod::Normal,
        flash_surcharge: false,
    };
    for (aim, surcharge) in [
        (Target::Card(own), 0),
        (Target::Card(foreign), 8),
        (Target::Player(q), 8),
    ] {
        let mut game = root.clone();
        act(&mut game, action.clone());
        act(&mut game, Action::ChooseTarget { target: aim });
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        if surcharge > 0 {
            reject(
                &mut game,
                Action::PayCosts {
                    payment: [0, 0, 0, 1, 0, 0],
                },
            );
        }
        act(
            &mut game,
            Action::PayCosts {
                payment: [0, 0, 0, 1, 0, surcharge],
            },
        );
        settle(&mut game);
        assert_eq!(visible(&game, p, spell).zone, Zone::Exile);
        match aim {
            Target::Card(id) => assert_eq!(visible(&game, p, id).damage, 2),
            Target::Player(player) => {
                assert_eq!(game.observe(player).players[player.index()].life, 18)
            }
            _ => unreachable!(),
        }
    }
    next_main(&mut root, q);
    act(&mut root, Action::Pass);
    assert!(root.legal_actions().contains(&activate(source, 0)));
}

#[test]
fn talents_matches_the_target_spells_name_across_three_zones_and_replaces_only_hand_exiles() {
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(q);
    let spell = put(&mut game, p, "Test of Talents", Zone::Hand);
    let bolt = put(&mut game, q, "Shock", Zone::Hand);
    let copy_in_hand = put(&mut game, q, "Shock", Zone::Hand);
    let grave = put(&mut game, q, "Shock", Zone::Graveyard);
    let library = put(&mut game, q, "Shock", Zone::Library);
    let other = put(&mut game, p, "Shock", Zone::Graveyard);
    let different = put(&mut game, q, "Island", Zone::Hand);
    cast(&mut game, bolt, Some(Target::Player(p)));
    act(&mut game, Action::Pass);
    cast(&mut game, spell, Some(Target::Spell(bolt)));
    passes(&mut game);
    assert!(game.observe(q).effect_choice.is_none());
    let known = game
        .observe(p)
        .effect_choice
        .unwrap()
        .inspected_cards
        .unwrap();
    assert!(known.iter().any(|o| o.id == library));
    for id in [other, different] {
        let reference = game.object_ref(id);
        reject(
            &mut game,
            Action::SelectResolutionExile { object: reference },
        );
    }
    for id in [copy_in_hand, grave, library] {
        let reference = game.object_ref(id);
        act(
            &mut game,
            Action::SelectResolutionExile { object: reference },
        );
    }
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(visible(&game, p, bolt).zone, Zone::Graveyard);
    for id in [copy_in_hand, grave, library] {
        assert_eq!(visible(&game, p, id).zone, Zone::Exile);
    }
    assert_eq!(game.observe(q).players[q.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.observe(p).players[p.index()].life, 20);
}
