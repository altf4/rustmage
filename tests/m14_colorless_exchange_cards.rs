use crate::{
    activation,
    flows::tokens,
    forks::{aim, branch},
    passes, pay_with,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn cauldron_demands_a_live_friendly_newt_only_for_the_drain() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let pot = put(&mut g, p, "Bubbling Cauldron", Battlefield);
        let bear = put(&mut g, p, "Bear Cub", Battlefield);
        let enemy = put(&mut g, p.other(), "Festering Newt", Battlefield);
        reject(&mut g, activation(pot, 1));
        let mut plain = g.clone();
        branch(&mut plain, activation(pot, 0));
        pay_with(&mut plain, bear);
        assert!(plain.object_view(pot).tapped);
        assert_eq!(plain.object_view(bear).zone, Graveyard);
        settle(&mut plain);
        assert_eq!(plain.state.players[p.index()].life, 24);
        assert_eq!(plain.state.players[p.other().index()].life, 20);

        // The copy's printed name is irrelevant to both payment and the death trigger.
        let original = put(&mut g, p, "Festering Newt", Battlefield);
        let copy = put(&mut g, p, "Mirror Image", Hand);
        cast(&mut g, copy, None);
        passes(&mut g);
        let object = Some(g.object_ref(original));
        branch(&mut g, Action::ChooseEntryCopy { object });
        settle(&mut g);
        assert_eq!(g.object_view(copy).name(), "Festering Newt");
        g.state.players[p.index()].mana = [0; 6];
        reject(&mut g, activation(pot, 1));
        g.state.players[p.index()].mana[5] = 1;
        branch(&mut g, activation(pot, 1));
        for bad in [bear, enemy, pot] {
            let object = g.object_ref(bad);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        pay_with(&mut g, copy);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.object_view(copy).zone, Graveyard);
        assert!(g.object_view(pot).tapped);
        aim(&mut g, Target::Card(enemy));
        passes(&mut g);
        assert_eq!(g.object_view(enemy).zone, Graveyard);
        aim(&mut g, Target::Card(bear));
        settle(&mut g);
        assert_eq!(stats(&g, bear), (1, 1));
        assert_eq!(g.state.players[p.index()].life, 24);
        assert_eq!(g.state.players[p.other().index()].life, 16);
    }
}

#[test]
fn trading_post_discards_privately_and_pays_life_before_the_goat_exists() {
    let mut g = scenario(P);
    let post = put(&mut g, P, "Trading Post", Battlefield);
    reject(&mut g, activation(post, 0));
    let card = put(&mut g, P, "Shock", Hand);
    g.state.players[0].mana = [0; 6];
    for ability in [0, 1, 3] {
        reject(&mut g, activation(post, ability));
    }
    g.state.players[0].mana[5] = 1;
    let mut discard = g.clone();
    branch(&mut discard, activation(post, 0));
    assert!(discard.observe(Q).additional_cost.is_none());
    pay_with(&mut discard, card);
    assert_eq!(discard.object_view(card).zone, Graveyard);
    assert_eq!(discard.state.players[0].life, 20);
    assert!(discard.object_view(post).tapped);
    settle(&mut discard);
    assert_eq!(discard.state.players[0].life, 24);

    let goat = Card::from_catalogue_id(10344);
    branch(&mut g, activation(post, 1));
    pay(&mut g);
    assert_eq!(g.state.players[0].life, 19);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(post).tapped);
    assert!(tokens(&g, P, goat).is_empty());
    settle(&mut g);
    let goats = tokens(&g, P, goat);
    assert_eq!(goats.len(), 1);
    let view = g.object_view(goats[0]);
    assert!(view.has_subtype("Goat"));
    assert_eq!(view.colors, colors::WHITE);
    assert_eq!(stats(&g, goats[0]), (0, 1));
}

#[test]
fn post_targets_before_sacrificing_and_can_itself_buy_a_draw() {
    let mut g = scenario(P);
    let post = put(&mut g, P, "Trading Post", Battlefield);
    let material = put(&mut g, P, "Sliver Construct", Battlefield);
    let wrong = put(&mut g, P, "Hill Giant", Graveyard);
    let foreign = put(&mut g, Q, "Millstone", Graveyard);
    reject(&mut g, activation(post, 2));
    let pick = put(&mut g, P, "Ring of Three Wishes", Graveyard);
    let mut draw = g.clone();
    branch(&mut draw, activation(post, 3));
    pay_with(&mut draw, post);
    assert_eq!(draw.object_view(post).zone, Graveyard);
    assert_eq!(draw.state.players[0].cards_drawn_this_turn, 0);
    settle(&mut draw);
    assert_eq!(draw.state.players[0].cards_drawn_this_turn, 1);

    branch(&mut g, activation(post, 2));
    for bad in [material, wrong, foreign] {
        reject(&mut g, target_card(bad));
    }
    aim(&mut g, Target::Card(pick));
    let object = g.object_ref(post);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    pay_with(&mut g, material);
    assert_eq!(g.object_view(material).zone, Graveyard);
    assert!(g.object_view(post).tapped);
    let mut blink = g.clone();
    blink.move_object(pick, Exile);
    blink.move_object(pick, Graveyard);
    settle(&mut blink);
    assert_eq!(blink.object_view(pick).zone, Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(pick).zone, Hand);
}

#[test]
fn elixir_moves_to_its_owner_and_only_the_activators_graveyard_follows() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let elixir = put(&mut g, owner, "Elixir of Immortality", Battlefield);
        if owner == Q {
            g.change_controller(g.object_ref(elixir), P);
        }
        let ours = put(&mut g, P, "Shock", Graveyard);
        let theirs = put(&mut g, Q, "Shock", Graveyard);
        g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut g, activation(elixir, 0));
        g.state.players[0].mana[5] = 2;
        branch(&mut g, activation(elixir, 0));
        pay(&mut g);
        assert!(g.object_view(elixir).tapped);
        assert_eq!(g.state.players[0].life, 20);
        let mut flicker = g.clone();
        flicker.move_object(elixir, Exile);
        flicker.move_object(elixir, Battlefield);
        settle(&mut flicker);
        assert_eq!(flicker.object_view(elixir).zone, Battlefield);
        assert_eq!(flicker.object_view(ours).zone, Library);
        assert_eq!(flicker.state.players[0].life, 25);
        act(&mut g, Action::Pass);
        let mut rng = g.state.rng;
        branch(&mut g, Action::Pass);
        assert_eq!(g.state.players[0].life, 25);
        assert!(g.state.players[owner.index()].library.contains(&elixir));
        assert!(g.state.players[0].library.contains(&ours));
        assert_eq!(g.object_view(theirs).zone, Graveyard);
        for p in [P, Q] {
            if p == P || p == owner {
                rng.shuffle(&mut g.state.players[p.index()].library.to_vec());
            }
        }
        assert_eq!(g.state.rng, rng);
    }
}

#[test]
fn ring_has_three_mandatory_private_searches_even_on_the_other_turn() {
    let mut g = scenario(P);
    let ring = put(&mut g, P, "Ring of Three Wishes", Hand);
    cast(&mut g, ring, None);
    settle(&mut g);
    assert_eq!(g.counter_count(ring, CounterKind::Wish), 3);
    let activate = Action::AnnounceActivate {
        card: ring,
        ability: 0,
        counter_payment: Counters::of(CounterKind::Wish, 1),
    };
    g.state.active = Q;
    for (i, name) in ["Shock", "Swamp", "Hill Giant"].into_iter().enumerate() {
        let card = put(&mut g, P, name, Library);
        g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
        reject(&mut g, activate.clone());
        g.state.players[0].mana[5] = 5;
        reject(&mut g, activation(ring, 0));
        branch(&mut g, activate.clone());
        pay(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert!(g.object_view(ring).tapped);
        assert_eq!(g.counter_count(ring, CounterKind::Wish), 2 - i as u64);
        passes(&mut g);
        assert!(g.observe(Q).search_choice.is_none());
        reject(&mut g, Action::FinishSearch);
        let rng = g.state.rng;
        branch(&mut g, Action::ChooseSearch { card });
        branch(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_ne!(rng, g.state.rng);
        assert_eq!(g.object_view(card).zone, Hand);
        assert!(!g.observe(Q).known_hand.contains(&g.object_ref(card)));
        assert_eq!(g.object_view(ring).controller, P);
        g.state.objects[ring as usize].tapped = false;
        g.state.priority = P;
    }
    g.state.players[0].mana = [8; 6];
    reject(&mut g, activate);
}
