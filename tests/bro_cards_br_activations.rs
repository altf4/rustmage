use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn activate(g: &mut Game, card: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}
fn finish(g: &mut Game, cost_card: Option<CardId>) {
    for _ in 0..12 {
        if g.state.announcing.is_none() {
            return;
        }
        let object = cost_card.map(|id| g.object_ref(id));
        choose(g, |a| {
            matches!(a,Action::ChooseAdditionalCost{object:o} if Some(*o)==object)
                || matches!(
                    a,
                    Action::PayCosts { .. }
                        | Action::BeginOrderedCosts
                        | Action::FinishTargets
                        | Action::ChooseCastCost { .. }
                        | Action::ChooseActivationCost { .. }
                )
        });
    }
    panic!("payment incomplete");
}
fn reach(g: &mut Game, action: &Action) {
    for _ in 0..16 {
        if g.legal_actions().contains(action) {
            return;
        }
        choose(g, |a| matches!(a, Action::Pass | Action::PutTrigger { .. }));
    }
    panic!("missing {action:?}");
}
fn pick(g: &mut Game, id: CardId) {
    let action = Action::Sacrifice {
        object: g.object_ref(id),
    };
    reach(g, &action);
    act(g, action);
}
#[test]
fn sacrifice_spells_pay_before_resolution_and_pyrrhic_blast_remembers_power() {
    let p = Player::P1;
    for name in ["Powerstone Fracture", "Pyrrhic Blast"] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        let chosen = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        let target = if name == "Pyrrhic Blast" {
            Target::Player(p.other())
        } else {
            Target::Card(enemy)
        };
        act(&mut g, Action::AnnounceCast { card: spell });
        act(&mut g, Action::ChooseTarget { target });
        finish(&mut g, Some(chosen));
        assert_eq!(g.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(g.object_view(enemy).zone, Zone::Battlefield);
        settle(&mut g);
        if name == "Powerstone Fracture" {
            assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.state.players[p.other().index()].life, 17);
            assert_eq!(g.hand_count(p), 1);
        }
    }
}
#[test]
fn thraxodemon_and_strongbull_feed_the_goblin_once_for_multiple_sacrifices() {
    let p = Player::P0;
    let mut g = scenario(p);
    let goblin = put(&mut g, p, "Goblin Blast-Runner", Zone::Battlefield);
    let demon = put(&mut g, p, "Thraxodemon", Zone::Battlefield);
    let bull = put(&mut g, p, "Penregon Strongbull", Zone::Battlefield);
    let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&g, goblin), (1, 2));
    activate(&mut g, demon, 0);
    let illegal = Action::ChooseAdditionalCost {
        object: g.object_ref(demon),
    };
    reject(&mut g, illegal);
    finish(&mut g, Some(bear));
    settle(&mut g);
    assert!(g.object_view(demon).tapped);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(stats(&g, goblin), (3, 2));
    assert!(g.keywords(goblin).contains(Keywords::MENACE));
    activate(&mut g, bull, 0);
    finish(&mut g, Some(bow));
    settle(&mut g);
    assert_eq!(stats(&g, bull), (3, 4));
    assert_eq!(stats(&g, goblin), (3, 2));
    assert_eq!(g.state.players[p.other().index()].life, 19);
}
#[test]
fn acrobat_can_decline_or_sacrifice_another_permanent_for_flying() {
    let p = Player::P1;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Kill-Zone Acrobat", Zone::Battlefield);
    let food = put(&mut g, p, "Short Bow", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: id });
    act(&mut g, Action::FinishAttackers);
    let no = Action::DeclineEffectPayment;
    reach(&mut g, &no);
    let mut decline = g.clone();
    act(&mut decline, no);
    settle(&mut decline);
    assert!(!decline.keywords(id).contains(Keywords::FLYING));
    let illegal = Action::Sacrifice {
        object: g.object_ref(id),
    };
    reject(&mut g, illegal);
    pick(&mut g, food);
    settle(&mut g);
    assert!(g.keywords(id).contains(Keywords::FLYING));
    assert_eq!(g.object_view(food).zone, Zone::Graveyard);
}
#[test]
fn the_altar_pays_for_mana_or_creates_a_three_three_artifact_zombie() {
    let p = Player::P0;
    for mana in [true, false] {
        let mut g = scenario(p);
        let id = put(&mut g, p, "Transmogrant Altar", Zone::Battlefield);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 2];
        if mana {
            act(
                &mut g,
                Action::AnnounceMana {
                    card: id,
                    ability: 0,
                    counter_payment: Counters::default(),
                    production: [0, 0, 0, 0, 0, 3],
                },
            );
        } else {
            activate(&mut g, id, 1);
        }
        finish(&mut g, Some(bear));
        settle(&mut g);
        assert!(g.object_view(id).tapped);
        assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
        if mana {
            assert_eq!(g.state.players[p.index()].mana, [0, 0, 0, 0, 0, 5]);
        } else {
            let last = g.state.objects.len() as CardId - 1;
            assert!(g.has_subtype(last, "Zombie"));
            assert!(g.object_view(last).kinds & 16 != 0);
            assert_eq!(stats(&g, last), (3, 3));
        }
    }
}
#[test]
fn reunion_and_mishra_discard_and_draw_with_different_costs_and_triggers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mishra = put(&mut g, p, "Mishra, Excavation Prodigy", Zone::Battlefield);
    assert!(g.keywords(mishra).contains(Keywords::HASTE));
    let reunion = put(&mut g, p, "Bitter Reunion", Zone::Hand);
    let first = put(&mut g, p, "Short Bow", Zone::Hand);
    let second = put(&mut g, p, "Short Bow", Zone::Hand);
    cast(&mut g, reunion, None);
    let discard = Action::Discard { card: first };
    reach(&mut g, &discard);
    act(&mut g, discard);
    let before = g.state.players[p.index()].mana[3];
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana[3], before + 2);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    activate(&mut g, mishra, 0);
    finish(&mut g, Some(second));
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    assert!(g.object_view(mishra).tapped);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    activate(&mut g, reunion, 0);
    finish(&mut g, None);
    settle(&mut g);
    assert!(g.keywords(bear).contains(Keywords::HASTE));
    assert_eq!(g.object_view(reunion).zone, Zone::Graveyard);
}
#[test]
fn stoneseeker_sacrifices_a_chosen_powerstone_and_rivalry_returns_control_at_cleanup() {
    let p = Player::P0;
    let mut g = scenario(p);
    let stone = put(&mut g, p, "Horned Stoneseeker", Zone::Hand);
    cast(&mut g, stone, None);
    settle(&mut g);
    assert!(g.keywords(stone).contains(Keywords::MENACE));
    let original = g.state.objects.len() as CardId - 1;
    assert!(g.object_view(original).tapped && g.has_subtype(original, "Powerstone"));
    let bow = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    g.state.objects[bow as usize].tapped = true;
    let spell = put(&mut g, p, "Sibling Rivalry", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bow)));
    settle(&mut g);
    assert_eq!(g.object_view(bow).controller, p);
    assert!(!g.object_view(bow).tapped);
    assert!(g.keywords(bow).contains(Keywords::HASTE));
    let another = g.state.objects.len() as CardId - 1;
    assert_ne!(original, another);
    assert!(g.object_view(another).tapped && g.has_subtype(another, "Powerstone"));
    g.sacrifice_batch(&[(p, stone)]);
    g.prepare_triggers();
    pick(&mut g, another);
    settle(&mut g);
    assert_ne!(g.object_view(another).zone, Zone::Battlefield);
    assert_eq!(g.object_view(original).zone, Zone::Battlefield);
    g.finish_cleanup();
    assert_eq!(g.object_view(bow).controller, p.other());
}
#[test]
fn animist_targets_only_a_controlled_noncreature_artifact_and_sprite_survives_a_fight() {
    let p = Player::P1;
    let mut g = scenario(p);
    let animist = put(&mut g, p, "Alloy Animist", Zone::Battlefield);
    let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let ginger = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    let opposing = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
    activate(&mut g, animist, 0);
    for id in [ginger, opposing] {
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
            target: Target::Card(bow),
        },
    );
    finish(&mut g, None);
    settle(&mut g);
    assert_eq!(stats(&g, bow), (4, 4));
    assert!(g.object_view(bow).is_creature());
    let mut cleanup = g.clone();
    cleanup.finish_cleanup();
    assert!(!cleanup.object_view(bow).is_creature());
    let sprite = put(&mut g, p, "Argothian Sprite", Zone::Battlefield);
    activate(&mut g, sprite, 0);
    finish(&mut g, None);
    settle(&mut g);
    assert_eq!(stats(&g, sprite), (4, 4));
    let opposing_ginger = put(&mut g, p.other(), "Gingerbrute", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    assert!(g.can_block_pair(blocker, sprite));
    assert!(!g.can_block_pair(opposing_ginger, sprite));
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let fight = put(&mut g, p, "Epic Confrontation", Zone::Hand);
    announce(&mut g, fight, &[Target::Card(sprite), Target::Card(giant)]);
    settle(&mut g);
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
    assert_eq!(stats(&g, sprite), (5, 6));
    assert_eq!(g.object_view(sprite).damage, 3);
}
#[test]
fn stalwart_and_a_second_distinct_artifact_make_a_chosen_color() {
    let p = Player::P0;
    let mut g = scenario(p);
    let id = put(&mut g, p, "Citanul Stalwart", Zone::Battlefield);
    let bow = put(&mut g, p, "Short Bow", Zone::Battlefield);
    g.state.players[p.index()].mana = [0; 6];
    act(
        &mut g,
        Action::AnnounceMana {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        },
    );
    finish(&mut g, Some(bow));
    settle(&mut g);
    assert!(g.object_view(id).tapped && g.object_view(bow).tapped);
    assert_eq!(g.state.players[p.index()].mana, [0, 1, 0, 0, 0, 0]);
}
#[test]
fn equipment_bonuses_follow_the_wearer_and_crown_draws_when_it_dies() {
    let p = Player::P1;
    for (name, bonus) in [("Dredging Claw", 1), ("Transmogrant's Crown", 2)] {
        let mut g = scenario(p);
        let equip = put(&mut g, p, name, Zone::Battlefield);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        if bonus == 2 {
            g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 0];
        }
        activate(&mut g, equip, 0);
        if g.legal_actions()
            .contains(&Action::ChooseActivationCost { cost: 1 })
        {
            act(&mut g, Action::ChooseActivationCost { cost: 1 });
        }
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(bear),
            },
        );
        finish(&mut g, None);
        settle(&mut g);
        assert_eq!(stats(&g, bear), (2 + bonus, 2));
        assert_eq!(g.keywords(bear).contains(Keywords::MENACE), bonus == 1);
        g.sacrifice_batch(&[(p, bear)]);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.hand_count(p), if bonus == 2 { 1 } else { 0 });
    }
}
#[test]
fn destiny_grants_the_enchanted_creature_firebreathing_and_returns_to_hand_while_audacity_draws() {
    let p = Player::P1;
    for name in ["Draconic Destiny", "Audacity"] {
        let mut g = scenario(p);
        let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(bear)));
        settle(&mut g);
        if name == "Draconic Destiny" {
            assert!(
                g.keywords(bear)
                    .contains(Keywords::FLYING.union(Keywords::HASTE))
            );
            assert!(g.has_subtype(bear, "Bear") && g.has_subtype(bear, "Dragon"));
            assert_eq!(stats(&g, bear), (3, 3));
            let grantor = g.object_ref(aura);
            act(
                &mut g,
                Action::AnnounceAttachedAbility {
                    grantor,
                    ability: 0,
                },
            );
            finish(&mut g, None);
            settle(&mut g);
            assert_eq!(stats(&g, bear), (4, 3));
        } else {
            assert_eq!(stats(&g, bear), (4, 2));
            assert!(g.keywords(bear).contains(Keywords::TRAMPLE));
        }
        g.sacrifice_batch(&[(p, bear)]);
        g.state_based_actions();
        g.give_priority();
        g.prepare_triggers();
        settle(&mut g);
        if name == "Draconic Destiny" {
            assert_eq!(g.object_view(aura).zone, Zone::Hand);
        } else {
            assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        }
    }
}
#[test]
fn one_optional_attachment_per_returned_creature_in_a_simultaneous_mixed_control_batch() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bow = put(&mut game, player, "Dredging Claw", Zone::Battlefield);
    let mine = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let stolen = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    let theirs = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
    let artifact = put(&mut game, player, "Short Bow", Zone::Graveyard);
    let from_hand = put(&mut game, player, "Bear Cub", Zone::Hand);
    // The noncreature is under the opponent's control, so it does not
    // duplicate the original Equipment's triggers for our graveyard.
    let moves = [
        (mine, player),
        (stolen, opponent),
        (theirs, player),
        (artifact, opponent),
        (from_hand, player),
    ]
    .map(|(card, controller)| {
        let mut movement = game.entry_move(card, Zone::Battlefield, false);
        movement.controller = controller;
        movement
    });
    game.stage_entries(Vec::from(moves), None);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    }
    let own_triggers = game
        .state
        .stack
        .iter()
        .filter(|item| item.source.unwrap().id == bow)
        .collect::<Vec<_>>();
    assert_eq!(own_triggers.len(), 2);
    for id in [mine, stolen] {
        assert!(
            own_triggers
                .iter()
                .any(|item| item.entering_object == Some(game.object_ref(id)))
        );
    }
    while let Some(packet) = game.state.stack.last() {
        let attach = packet.source.unwrap().id == bow
            && packet.entering_object == Some(game.object_ref(stolen));
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::ChooseOptional { accept: attach });
    }
    settle(&mut game);
    assert_eq!(
        game.object_view(bow).attached_to,
        Some(game.object_ref(stolen))
    );
    assert_eq!(game.object_view(stolen).controller, opponent);
}
