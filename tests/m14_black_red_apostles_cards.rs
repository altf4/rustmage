//! Death observers and the exact cost and search of Shadowborn Apostle.
use crate::{
    activation,
    flows::{advance, resolve, start_step, tokens},
    forks::{aim, branch},
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn zombies(g: &Game, count: usize) {
    let made = tokens(g, P, Card::from_catalogue_id(5258));
    assert_eq!(made.len(), count);
    for id in made {
        let view = g.object_view(id);
        assert_eq!(view.colors, colors::BLACK);
        assert!(g.has_subtype(id, "Zombie"));
        assert!(view.tapped);
        assert_eq!(stats(g, id), (2, 2));
    }
}

fn material(object: ObjectRef) -> Action {
    Action::ChooseAdditionalCost { object }
}

#[test]
fn six_apostles_pay_together_and_the_deaths_resolve_before_the_private_search() {
    let apostle = Card::from_name("Shadowborn Apostle").unwrap();
    assert_eq!(apostle.info().deck_limit, None);
    let game = |card| {
        Game::new(Config {
            decks: [vec![card; 60], vec![Card::Forest; 60]],
            seed: 20270102,
            starting_player: P,
            deck_rules: DeckRules::Constructed,
        })
    };
    assert!(game(apostle).is_ok());
    assert!(game(Card::from_name("Shadowborn Demon").unwrap()).is_err());

    let mut g = scenario(P);
    let five = [(); 5].map(|_| spawn(&mut g, P, apostle, Battlefield));
    let wrong = put(&mut g, P, "Xathrid Necromancer", Battlefield);
    let enemy = spawn(&mut g, Q, apostle, Battlefield);
    let source = five[0];
    reject(&mut g, activation(source, 0));
    let sixth = spawn(&mut g, P, apostle, Battlefield);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, activation(source, 0));
    g.state.players[0].mana = [0, 0, 1, 0, 0, 0];
    let mut seventh = g.clone();
    let stolen = spawn(&mut seventh, Q, apostle, Battlefield);
    seventh.change_controller(seventh.object_ref(stolen), P);
    act(&mut seventh, activation(source, 0));
    for id in [five[1], five[2], five[3], five[4], sixth, stolen] {
        let choice = material(seventh.object_ref(id));
        act(&mut seventh, choice);
    }
    pay(&mut seventh);
    assert!(seventh.on_battlefield(source));
    assert_eq!(seventh.object_view(stolen).zone, Graveyard);
    assert_eq!(seventh.object_view(stolen).owner, Q);

    put(&mut g, P, "Dark Prophecy", Battlefield);
    let demon = put(&mut g, P, "Shadowborn Demon", Library);
    let changeling = put(&mut g, P, "Universal Automaton", Library);
    let noncreature = put(&mut g, P, "Firdoch Core", Library);
    let human = spawn(&mut g, P, apostle, Library);
    for _ in 0..6 {
        put(&mut g, P, "Swamp", Library);
    }
    branch(&mut g, activation(source, 0));
    for id in [enemy, wrong] {
        let choice = material(g.object_ref(id));
        reject(&mut g, choice);
    }
    for id in five.into_iter().chain([sixth]) {
        let choice = material(g.object_ref(id));
        branch(&mut g, choice);
        assert!(g.on_battlefield(id));
        if id == source {
            let twice = material(g.object_ref(id));
            reject(&mut g, twice);
        }
    }
    pay(&mut g);
    for id in five.into_iter().chain([sixth]) {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    advance(&mut g, |g| {
        g.state.pending == Pending::Priority && g.state.stack.len() == 13
    });
    assert_eq!(g.state.players[0].life, 20);
    advance(&mut g, |g| g.state.stack.len() == 1);
    zombies(&g, 6);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 6);
    assert_eq!(g.state.players[0].life, 14);
    assert_eq!(g.object_view(demon).zone, Library);
    passes(&mut g);
    assert!(g.observe(P).search_choice.is_some());
    assert!(g.observe(Q).search_choice.is_none());
    assert!(g.observe(Q).actions.is_empty());
    for card in [human, noncreature] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    assert!(
        g.legal_actions()
            .contains(&Action::ChooseSearch { card: changeling })
    );
    let rng = g.state.rng;
    let mut miss = g.clone();
    branch(&mut miss, Action::FinishSearch);
    settle(&mut miss);
    assert_eq!(miss.object_view(demon).zone, Library);
    assert_ne!(miss.state.rng, rng);

    branch(&mut g, Action::ChooseSearch { card: demon });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    assert_ne!(g.state.rng, rng);
    assert!(g.on_battlefield(demon));
    assert!(!g.object_view(demon).tapped);
    assert!(g.keywords(demon).contains(Keywords::FLYING));
    assert_eq!(stats(&g, demon), (5, 6));
    aim(&mut g, Target::Card(enemy));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Graveyard);
    assert_eq!(g.state.players[0].life, 14);
    start_step(&mut g, Step::Upkeep);
    assert!(g.state.stack.is_empty());
}

#[test]
fn a_sweep_counts_friendly_humans_for_xathrid_and_every_friendly_creature_for_prophecy() {
    let mut g = scenario(P);
    let necromancer = put(&mut g, P, "Xathrid Necromancer", Battlefield);
    let human = put(&mut g, P, "Shadowborn Apostle", Battlefield);
    let opponent = put(&mut g, Q, "Shadowborn Apostle", Battlefield);
    put(&mut g, P, "Dark Prophecy", Battlefield);
    let gone = put(&mut g, P, "Shadowborn Apostle", Battlefield);
    g.move_object(gone, Exile);
    let tokens_spell = put(&mut g, P, "Raise the Alarm", Hand);
    cast(&mut g, tokens_spell, None);
    settle(&mut g);
    assert_eq!(g.controlled_token_ids(P).count(), 2);
    let sweep = put(&mut g, P, "Day of Judgment", Hand);
    cast(&mut g, sweep, None);
    resolve(&mut g);
    for id in [human, opponent, necromancer] {
        assert_eq!(g.object_view(id).zone, Graveyard);
    }
    zombies(&g, 2);
    assert_eq!(g.state.players[0].life, 16);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 4);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn shadowborn_demon_must_kill_a_non_demon_and_checks_six_creature_cards_twice() {
    let mut g = scenario(P);
    let only = put(&mut g, P, "Bear Cub", Battlefield);
    let changeling = put(&mut g, Q, "Universal Automaton", Battlefield);
    let demon = put(&mut g, P, "Shadowborn Demon", Hand);
    cast(&mut g, demon, None);
    passes(&mut g);
    reject(&mut g, target_card(demon));
    reject(&mut g, target_card(changeling));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(only));
    settle(&mut g);
    assert_eq!(g.object_view(only).zone, Graveyard);
    for _ in 0..4 {
        put(&mut g, P, "Bear Cub", Graveyard);
    }
    put(&mut g, P, "Forest", Graveyard);
    put(&mut g, Q, "Bear Cub", Graveyard);
    let other = put(&mut g, P, "Hill Giant", Battlefield);
    let mut six = g.clone();
    six.move_object(other, Graveyard);
    start_step(&mut six, Step::Upkeep);
    assert!(six.state.stack.is_empty());
    six.move_object(only, Exile);
    assert!(six.state.stack.is_empty());

    let mut theirs = g.clone();
    theirs.state.active = Q;
    start_step(&mut theirs, Step::Upkeep);
    assert!(theirs.state.stack.is_empty());
    start_step(&mut g, Step::Upkeep);
    assert_eq!(g.state.stack.len(), 1);
    let mut added = g.clone();
    added.move_object(other, Graveyard);
    settle(&mut added);
    assert!(added.on_battlefield(demon));

    passes(&mut g);
    let wrong = Action::Sacrifice {
        object: g.object_ref(changeling),
    };
    reject(&mut g, wrong);
    for id in [other, demon] {
        let mut child = g.clone();
        branch(
            &mut child,
            Action::Sacrifice {
                object: g.object_ref(id),
            },
        );
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Graveyard);
    }
}
