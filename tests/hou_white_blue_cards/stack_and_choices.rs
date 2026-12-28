use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn announce_activation(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
}

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn two_fraying_sanity_auras_count_actual_arrivals_from_their_own_resolution() {
    let mut game = scenario(P);
    let foe = P.other();
    for _ in 0..2 {
        let aura = put(&mut game, P, "Fraying Sanity", Zone::Hand);
        cast(&mut game, aura, Some(Target::Player(foe)));
        settle(&mut game);
        assert_eq!(game.object_view(aura).attached_to_player, Some(foe));
    }
    let axe = put(&mut game, foe, "Shock", Zone::Hand);
    game.state.priority = foe;
    cast(&mut game, axe, Some(Target::Player(P)));
    settle(&mut game);
    assert_eq!(game.object_view(axe).zone, Zone::Graveyard);
    let before = game.state.players[foe.index()].library.len();
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    order_triggers(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[foe.index()].library.len(), before - 3);
}

#[test]
fn gideons_defeat_distinguishes_a_white_attacking_gideon_from_other_creatures() {
    let mut game = scenario(P);
    let gideon = put(&mut game, P, "Gideon Blackblade", Zone::Battlefield);
    game.add_counter(gideon, CounterKind::Loyalty, 4);
    let lion = put(&mut game, P, "Savannah Lions", Zone::Battlefield);
    let idle = put(&mut game, P, "Savannah Lions", Zone::Battlefield);
    let defeat = put(&mut game, P, "Gideon's Defeat", Zone::Hand);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    for card in [gideon, lion] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    game.state.players[P.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut game, Action::AnnounceCast { card: defeat });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(idle),
        },
    );
    for (id, life) in [(gideon, 25), (lion, 20)] {
        let mut branch = game.clone();
        target(&mut branch, Target::Card(id));
        pay(&mut branch);
        settle(&mut branch);
        assert_eq!(branch.object_view(id).zone, Zone::Exile);
        assert_eq!(branch.state.players[P.index()].life, life);
    }
}

#[test]
fn jaces_defeat_counters_blue_and_only_the_actual_jace_spell_offers_scry() {
    for name in ["Jace, Arcane Strategist", "Opt"] {
        let foe = P.other();
        let mut game = scenario(foe);
        let blue = put(&mut game, foe, name, Zone::Hand);
        let defeat = put(&mut game, P, "Jace's Defeat", Zone::Hand);
        let red = put(&mut game, P, "Shock", Zone::Hand);
        cast(&mut game, blue, None);
        act(&mut game, Action::Pass);
        cast(&mut game, red, Some(Target::Player(foe)));
        let mut illegality = game.clone();
        act(&mut illegality, Action::AnnounceCast { card: defeat });
        reject(
            &mut illegality,
            Action::ChooseTarget {
                target: Target::Spell(red),
            },
        );
        pass_pair(&mut game);
        game.state.priority = P;
        cast(&mut game, defeat, Some(Target::Spell(blue)));
        pass_pair(&mut game);
        assert_eq!(game.object_view(blue).zone, Zone::Graveyard);
        if name.starts_with("Jace") {
            let looked = game.observe(P).library_choice.unwrap().remaining;
            assert_eq!(looked.len(), 2);
            assert!(game.observe(foe).library_choice.is_none());
            for object in looked {
                act(
                    &mut game,
                    Action::ArrangeLibrary {
                        card: object.id,
                        destination: LibraryDestination::Top,
                    },
                );
            }
        } else {
            assert!(game.observe(P).library_choice.is_none());
        }
        settle(&mut game);
    }
}

#[test]
fn hour_of_revelation_discounts_at_ten_and_destroys_all_nonlands() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Hour of Revelation", Zone::Hand);
    let land = put(&mut game, P.other(), "Island", Zone::Battlefield);
    let indestructible = put(&mut game, P, "Darksteel Colossus", Zone::Battlefield);
    let mut others: Vec<_> = (0..8)
        .map(|index| {
            put(
                &mut game,
                if index % 2 == 0 { P } else { P.other() },
                "Grizzly Bears",
                Zone::Battlefield,
            )
        })
        .collect();
    game.state.players[P.index()].mana = [3, 0, 0, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: spell });
    others.push(put(
        &mut game,
        P.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    ));
    cast(&mut game, spell, None);
    settle(&mut game);
    for id in others {
        assert_eq!(game.object_view(id).zone, Zone::Graveyard);
    }
    for id in [land, indestructible] {
        assert_eq!(game.object_view(id).zone, Zone::Battlefield);
    }
}

#[test]
fn nimble_cycles_over_an_opposing_activated_ability_without_countering_its_own_draw() {
    let foe = P.other();
    let mut game = scenario(foe);
    let pinger = put(&mut game, foe, "Prodigal Pyromancer", Zone::Battlefield);
    let bird = put(&mut game, P, "Nimble Obstructionist", Zone::Hand);
    announce_activation(&mut game, pinger, 0);
    target(&mut game, Target::Player(P));
    pay(&mut game);
    let original = game.state.stack.last().unwrap().id;
    act(&mut game, Action::Pass);
    let mut flash = game.clone();
    cast(&mut flash, bird, None);
    pass_pair(&mut flash);
    assert_eq!(stats(&flash, bird), (3, 1));
    assert!(flash.keywords(bird).contains(Keywords::FLYING));
    announce_activation(&mut game, bird, 0);
    pay(&mut game);
    let own = game.state.stack.last().unwrap().id;
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(own),
        },
    );
    target(&mut game, Target::Stack(original));
    settle(&mut game);
    assert_eq!(game.object_view(bird).zone, Zone::Graveyard);
    assert_eq!(game.state.players[P.index()].life, 20);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 1);
}

#[test]
fn solemnity_blocks_incoming_permanent_and_player_counters_but_not_loyalty() {
    let mut game = scenario(P);
    let enchantment = put(&mut game, P, "Solemnity", Zone::Hand);
    let protected = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(protected, CounterKind::PlusOne, 1);
    cast(&mut game, enchantment, None);
    settle(&mut game);
    let growth = put(&mut game, P, "Stony Strength", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(protected)));
    settle(&mut game);
    assert_eq!(game.counter_count(protected, CounterKind::PlusOne), 1);
    let poison = put(&mut game, P, "Prologue to Phyresis", Zone::Hand);
    cast(&mut game, poison, None);
    settle(&mut game);
    assert_eq!(game.state.players[P.other().index()].poison_counters, 0);
    let walker = put(&mut game, P, "Jace, Arcane Strategist", Zone::Hand);
    cast(&mut game, walker, None);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 4);
    game.move_object(enchantment, Zone::Graveyard);
    let growth = put(&mut game, P, "Stony Strength", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(protected)));
    settle(&mut game);
    assert_eq!(game.counter_count(protected, CounterKind::PlusOne), 2);
}

#[test]
fn supreme_will_has_independent_counter_tax_and_private_ordered_selection_modes() {
    let foe = P.other();
    let mut game = scenario(foe);
    let response = put(&mut game, P, "Supreme Will", Zone::Hand);
    let shock = put(&mut game, foe, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(P)));
    act(&mut game, Action::Pass);
    let mut tax = game.clone();
    act(&mut tax, Action::AnnounceCast { card: response });
    act(&mut tax, Action::ChooseMode { mode: 0 });
    target(&mut tax, Target::Spell(shock));
    pay(&mut tax);
    pass_pair(&mut tax);
    assert_eq!(tax.observe(foe).resolution_payment.unwrap().cost.generic, 3);
    act(&mut tax, Action::DeclineResolutionMana);
    assert_eq!(tax.object_view(shock).zone, Zone::Graveyard);
    assert_eq!(tax.state.players[P.index()].life, 20);

    let ordered =
        ["Island", "Plains", "Opt", "Forest"].map(|name| put(&mut game, P, name, Zone::Library));
    act(&mut game, Action::AnnounceCast { card: response });
    act(&mut game, Action::ChooseMode { mode: 1 });
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(P).library_selection.unwrap().remaining.len(),
        4
    );
    assert!(game.observe(foe).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: ordered[2] });
    act(&mut game, Action::FinishLibrarySelection);
    for id in [ordered[0], ordered[1], ordered[3]] {
        act(&mut game, Action::OrderLibraryBottom { card: id });
    }
    assert_eq!(game.object_view(ordered[2]).zone, Zone::Hand);
}

#[test]
fn swarm_offers_an_independent_spell_copy_and_accepts_new_targets() {
    let mut game = scenario(P);
    let swarm = put(&mut game, P, "Swarm Intelligence", Zone::Hand);
    let shock = put(&mut game, P, "Shock", Zone::Hand);
    let extra = put(&mut game, P.other(), "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, swarm, None);
    settle(&mut game);
    cast(&mut game, shock, Some(Target::Player(P.other())));
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.players[P.other().index()].life, 18);
    assert_eq!(decline.object_view(extra).zone, Zone::Battlefield);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::SetStackTarget {
            index: 0,
            target: Target::Card(extra),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[P.other().index()].life, 18);
    assert_eq!(game.object_view(extra).zone, Zone::Graveyard);
}

#[test]
fn tragic_lesson_draws_first_then_returns_a_land_or_discards() {
    let mut game = scenario(P);
    let lesson = put(&mut game, P, "Tragic Lesson", Zone::Hand);
    let land = put(&mut game, P, "Island", Zone::Battlefield);
    let foreign = put(&mut game, P.other(), "Forest", Zone::Battlefield);
    let draw = game.top_library_card(P).unwrap();
    cast(&mut game, lesson, None);
    pass_pair(&mut game);
    assert_eq!(game.state.players[P.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    act(&mut decline, Action::Discard { card: draw });
    assert_eq!(decline.object_view(draw).zone, Zone::Graveyard);
    assert_eq!(decline.object_view(land).zone, Zone::Battlefield);

    let object = game.object_ref(foreign);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    let object = game.object_ref(land);
    act(&mut game, Action::ChooseAdditionalCost { object });
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(draw).zone, Zone::Hand);
}

#[test]
fn tactics_returns_only_when_a_controlled_zombie_permanent_enters() {
    let mut game = scenario(P);
    let spell = put(&mut game, P, "Unconventional Tactics", Zone::Hand);
    let target_card = put(&mut game, P, "Grizzly Bears", Zone::Battlefield);
    let ordinary = put(&mut game, P, "Grizzly Bears", Zone::Hand);
    let zombie = put(&mut game, P, "Mummy Paramount", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target_card)));
    settle(&mut game);
    assert_eq!(stats(&game, target_card), (5, 5));
    assert!(game.keywords(target_card).contains(Keywords::FLYING));
    cast(&mut game, ordinary, None);
    settle(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    cast(&mut game, zombie, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(P).resolution_payment.unwrap().cost.colored,
        [1, 0, 0, 0, 0, 0]
    );
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [1, 0, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
}

fn split_library(game: &mut Game, count: usize) {
    assert_eq!(game.actor(), Some(P.other()));
    let looked = game.observe(P.other()).library_piles.unwrap().remaining;
    assert_eq!(looked.len(), count);
    assert_eq!(
        game.observe(P).library_piles.unwrap().remaining.len(),
        count
    );
    let first = looked[0].id;
    let second = looked[1].id;
    for (index, object) in looked.iter().enumerate() {
        act(
            game,
            Action::AssignLibraryPile {
                object: object.reference,
                pile: if index == 0 {
                    LibraryPile::First
                } else {
                    LibraryPile::Second
                },
            },
        );
    }
    act(
        game,
        Action::ChooseLibraryPile {
            pile: LibraryPile::First,
        },
    );
    assert_eq!(game.object_view(first).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn unesh_reveals_two_public_pile_decisions_and_discounts_a_later_sphinx() {
    let mut game = scenario(P);
    let unesh = put(&mut game, P, "Unesh, Criosphinx Sovereign", Zone::Hand);
    let next = put(&mut game, P, "Sphinx of Foresight", Zone::Hand);
    cast(&mut game, unesh, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    split_library(&mut game, 4);
    assert!(game.keywords(unesh).contains(Keywords::FLYING));
    game.state.players[P.index()].mana = [0, 2, 0, 0, 0, 0];
    cast(&mut game, next, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    split_library(&mut game, 4);
}
