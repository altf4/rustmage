//! A second spell enables surge. Only paying that price enables the entry bonus.
use crate::{
    iko::{aim, branch},
    ogw_br_cards::*,
    support::*,
};
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

fn surge(g: &Game, id: CardId, generic: u32, red: u32) -> Action {
    Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(id),
        face: CastFace::Normal,
        cost: ManaCost {
            generic,
            colored: [0, 0, 0, red, 0, 0],
        },
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    }
}

#[test]
fn fixed_prices_keep_printed_value_and_only_surged_entries_reward_the_caster() {
    for (name, normal, reduced, red) in [
        ("Boulder Salvo", 4, 1, 1),
        ("Goblin Freerunner", 3, 1, 1),
        ("Reckless Bushwhacker", 2, 1, 1),
        ("Tyrant of Valakut", 5, 3, 2),
    ] {
        let mut g = scenario(P);
        let card = ogw(&mut g, P, name, Zone::Hand);
        let route = surge(&g, card, reduced, red);
        reject(&mut g, route.clone());
        let ally = put(&mut g, P, "Grizzly Bears", Zone::Hand);
        cast(&mut g, ally, None);
        settle(&mut g);
        let enemy = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
        for surged in [false, true] {
            let mut game = g.clone();
            let generic = if surged { reduced } else { normal };
            game.state.players[0].mana = [0, 0, 0, red, 0, generic];
            if surged {
                reject(&mut game, Action::AnnounceCast { card });
                branch(&mut game, route.clone());
            } else {
                act(&mut game, Action::AnnounceCast { card });
            }
            if name == "Boulder Salvo" {
                reject(&mut game, aim_at(Target::Player(Q)));
                aim(&mut game, Target::Card(enemy));
            }
            pay(&mut game);
            assert_eq!(game.state.players[0].mana, [0; 6], "{name}");
            assert_eq!(
                game.state.stack[0].mana_value(),
                u64::from(normal + red),
                "{name}"
            );
            passes(&mut game);
            match name {
                "Boulder Salvo" => {
                    assert_eq!(game.object_view(enemy).damage, 4);
                    assert_eq!(game.object_view(card).zone, Zone::Graveyard);
                }
                "Goblin Freerunner" => {
                    assert_eq!(stats(&game, card), (3, 2));
                    assert!(game.keywords(card).contains(Keywords::MENACE));
                    assert!(game.has_subtype(card, "Ally"));
                    let other = put(&mut game, Q, "Bear Cub", Zone::Battlefield);
                    game.state.objects[card as usize].summoning_sick = false;
                    blockers(&mut game, card);
                    act(
                        &mut game,
                        Action::Block {
                            blocker: enemy,
                            attacker: card,
                        },
                    );
                    reject(&mut game, Action::FinishBlockers);
                    act(
                        &mut game,
                        Action::Block {
                            blocker: other,
                            attacker: card,
                        },
                    );
                    act(&mut game, Action::FinishBlockers);
                }
                "Reckless Bushwhacker" => {
                    assert_eq!(game.state.stack.len(), usize::from(surged));
                    assert!(game.keywords(card).contains(Keywords::HASTE));
                    let early = put(&mut game, P, "Bear Cub", Zone::Battlefield);
                    settle(&mut game);
                    let late = put(&mut game, P, "Bear Cub", Zone::Battlefield);
                    for id in [early, ally] {
                        assert_eq!(stats(&game, id), if surged { (3, 2) } else { (2, 2) });
                        assert_eq!(game.keywords(id).contains(Keywords::HASTE), surged);
                    }
                    assert_eq!(stats(&game, card), (2, 1));
                    assert_eq!(stats(&game, enemy), (0, 5));
                    assert_eq!(stats(&game, late), (2, 2));
                    assert!(!game.keywords(late).contains(Keywords::HASTE));
                    game.finish_cleanup();
                    assert_eq!(stats(&game, ally), (2, 2));
                    assert!(!game.keywords(ally).contains(Keywords::HASTE));
                }
                "Tyrant of Valakut" => {
                    assert_eq!(stats(&game, card), (5, 4));
                    assert!(game.keywords(card).contains(Keywords::FLYING));
                    if surged {
                        reject(&mut game, Action::FinishTargets);
                        aim(&mut game, Target::Player(Q));
                    }
                    settle(&mut game);
                    assert_eq!(game.state.players[1].life, if surged { 17 } else { 20 });
                    game.move_object(card, Zone::Exile);
                    game.move_object(card, Zone::Battlefield);
                    game.prepare_triggers();
                    settle(&mut game);
                    assert_eq!(game.state.players[1].life, if surged { 17 } else { 20 });
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn fall_of_the_titans_pays_one_or_two_x_and_never_divides_the_damage() {
    let mut g = scenario(P);
    let card = ogw(&mut g, P, "Fall of the Titans", Zone::Hand);
    let route = surge(&g, card, 0, 1);
    reject(&mut g, route.clone());
    let first = put(&mut g, P, "Ornithopter", Zone::Hand);
    cast(&mut g, first, None);
    settle(&mut g);
    let turtle = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 4];
    for (start, maximum) in [(Action::AnnounceCast { card }, 2), (route, 4)] {
        let mut game = g.clone();
        act(&mut game, start);
        reject(&mut game, Action::ChooseX { value: maximum + 1 });
        let mut zero = game.clone();
        act(&mut zero, Action::ChooseX { value: 0 });
        act(&mut zero, Action::FinishTargets);
        pay(&mut zero);
        settle(&mut zero);
        assert_eq!(zero.state.players[1].life, 20);
        assert_eq!(zero.state.players[0].mana, [0, 0, 0, 0, 0, 4]);
        branch(&mut game, Action::ChooseX { value: maximum });
        act(&mut game, aim_at(Target::Player(Q)));
        reject(&mut game, aim_at(Target::Player(Q)));
        aim(&mut game, Target::Card(turtle));
        pay(&mut game);
        assert_eq!(game.state.stack[0].mana_value(), 1 + 2 * u64::from(maximum));
        assert_eq!(game.state.players[0].mana, [0; 6]);
        let mut blinked = game.clone();
        blinked.move_object(turtle, Zone::Exile);
        blinked.move_object(turtle, Zone::Battlefield);
        for world in [&mut game, &mut blinked] {
            settle(world);
            assert_eq!(world.state.players[1].life, 20 - i128::from(maximum));
        }
        assert_eq!(game.object_view(turtle).damage, i128::from(maximum));
        assert_eq!(blinked.object_view(turtle).damage, 0);
    }
}

#[test]
fn pyromancers_assault_counts_itself_and_ignores_the_opponents_second_spell() {
    let mut g = scenario(P);
    enter(&mut g, "Pyromancer's Assault");
    let turtle = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let card = ogw(&mut g, P, "Goblin Freerunner", Zone::Hand);
    let route = surge(&g, card, 1, 1);
    act(&mut g, route);
    pay(&mut g);
    aim(&mut g, Target::Card(turtle));
    passes(&mut g);
    assert_eq!(g.object_view(turtle).damage, 2);
    assert_eq!(g.object_view(card).zone, Zone::Stack);
    settle(&mut g);
    for caster in [P, Q, Q] {
        if caster == Q {
            act(&mut g, Action::Pass);
        }
        let spell = put(&mut g, caster, "Shock", Zone::Hand);
        cast(&mut g, spell, Some(Target::Player(P)));
        settle(&mut g);
    }
    assert_eq!(g.state.players[0].life, 14);
    assert_eq!(g.state.players[1].life, 20);
}
