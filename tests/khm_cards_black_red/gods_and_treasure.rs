use super::*;

fn back(g: &mut Game, p: Player, name: &str) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    act(g, Action::AnnounceBack { card });
    pay(g);
    settle(g);
    card
}

#[test]
fn lantern_offers_the_target_three_distinct_outcomes_and_tergrid_reclaims_only_the_discard_or_sacrifice()
 {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    put(&mut g, p, "Tergrid, God of Fright", Zone::Battlefield);
    let lantern = back(&mut g, p, "Tergrid, God of Fright");
    let hand = put(&mut g, q, "Forest", Zone::Hand);
    let permanent = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let land = put(&mut g, q, "Forest", Zone::Battlefield);
    activate(&mut g, lantern, 0, &[Target::Player(q)]);
    pass_pair(&mut g);
    let own_land = g.object_ref(land);
    reject(&mut g, Action::Sacrifice { object: own_land });
    let mut life = g.clone();
    act(&mut life, Action::DeclineEffectPayment);
    settle(&mut life);
    assert_eq!(life.state.players[q.index()].life, 17);
    assert!(life.object_view(lantern).tapped);
    activate(&mut life, lantern, 1, &[]);
    settle(&mut life);
    assert!(!life.object_view(lantern).tapped);
    for (id, action) in [
        (hand, Action::Discard { card: hand }),
        (
            permanent,
            Action::Sacrifice {
                object: g.object_ref(permanent),
            },
        ),
    ] {
        let mut chosen = g.clone();
        act(&mut chosen, action);
        assert_eq!(chosen.object_view(id).zone, Zone::Graveyard);
        pass_pair(&mut chosen);
        let mut decline = chosen.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert_eq!(decline.object_view(id).zone, Zone::Graveyard);
        branch(&mut chosen, Action::ChooseOptional { accept: true });
        assert_eq!(
            (
                chosen.object_view(id).zone,
                chosen.object_view(id).controller
            ),
            (Zone::Battlefield, p)
        );
        assert_eq!(chosen.state.players[q.index()].life, 20);
    }
}

#[test]
fn valki_reveals_the_hand_requires_a_creature_and_copies_only_an_exile_with_the_chosen_value() {
    let p = Player::P0;
    let mut g = scenario(p);
    let angel = put(&mut g, p.other(), "Serra Angel", Zone::Hand);
    let land = put(&mut g, p.other(), "Island", Zone::Hand);
    let valki = put(&mut g, p, "Valki, God of Lies", Zone::Hand);
    cast(&mut g, valki, None);
    pass_pair(&mut g);
    pass_pair(&mut g);
    let wrong = Some(g.object_ref(land));
    reject(&mut g, Action::ChooseHandCard { object: wrong });
    let object = Some(g.object_ref(angel));
    branch(&mut g, Action::ChooseHandCard { object });
    assert_eq!(g.object_view(angel).zone, Zone::Exile);
    for mv in [2, 5] {
        let mut b = g.clone();
        act(&mut b, activation(valki, 0));
        act(&mut b, Action::ChooseX { value: mv });
        pay(&mut b);
        pass_pair(&mut b);
        if mv == 5 {
            let object = b.object_ref(angel);
            act(&mut b, Action::ChooseLinkedExile { object });
            assert!(
                b.object_view(valki)
                    .keywords
                    .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
            );
            assert_eq!(stats(&b, valki), (4, 4));
        } else {
            assert_eq!(stats(&b, valki), (2, 1));
        }
        b.move_object(valki, Zone::Graveyard);
        assert_eq!(b.object_view(angel).zone, Zone::Hand);
    }
}

#[test]
fn tibalts_three_loyalty_choices_grant_the_entry_emblem_only_the_exact_cards_exiled() {
    let p = Player::P1;
    let mut g = scenario(p);
    let walker = back(&mut g, p, "Valki, God of Lies");
    assert_eq!(g.object_view(walker).counters.loyalty, 5);
    let link = g.observe(p).entry_emblems[0];
    assert_eq!(link.source, g.object_ref(walker));
    assert_eq!(
        g.object_view(link.emblem.card).card,
        Card::from_catalogue_id(9306)
    );
    let top = put(&mut g, p, "Mountain", Zone::Library);
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Library);
    let body = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let graves = [
        put(&mut g, p, "Island", Zone::Graveyard),
        put(&mut g, p.other(), "Grizzly Bears", Zone::Graveyard),
    ];
    for slot in [0, 1, 2] {
        let mut b = g.clone();
        b.state.players[p.index()].mana = [0; 6];
        if slot == 2 {
            b.add_counter(walker, CounterKind::Loyalty, 3);
        }
        let targets = if slot == 1 {
            vec![Target::Card(body)]
        } else {
            vec![]
        };
        activate(&mut b, walker, slot, &targets);
        if slot == 2 {
            assert_eq!(b.object_view(walker).zone, Zone::Graveyard);
            assert_eq!(b.object_view(walker).name, "Valki, God of Lies");
            assert_ne!(b.object_ref(walker), link.source);
            assert_eq!(b.state.stack.len(), 1);
        }
        settle(&mut b);
        let chosen = match slot {
            0 => vec![top, foreign],
            1 => vec![body],
            _ => vec![graves[0], graves[1], walker],
        };
        let observed = b.observe(p);
        for id in [top, foreign, body, graves[0], graves[1], walker] {
            let linked = observed.exile_permissions.iter().any(|v| {
                v.source == Some(link.emblem)
                    && v.object == b.object_ref(id)
                    && v.player == p
                    && v.spend_any_color
            });
            assert_eq!(linked, chosen.contains(&id));
        }
        if slot == 2 {
            assert_eq!(b.object_view(walker).zone, Zone::Exile);
            assert_eq!(b.state.players[p.index()].mana, [0, 0, 0, 3, 0, 0]);
            act(&mut b, Action::AnnounceExile { card: walker });
            pay(&mut b);
            assert_eq!(b.object_view(walker).zone, Zone::Stack);
            assert_eq!(b.object_view(walker).name, "Valki, God of Lies");
            assert_eq!(b.state.players[p.index()].mana, [0, 0, 0, 1, 0, 0]);
        }
    }
}

#[test]
fn targeting_and_attacking_with_goldspan_create_treasures_with_both_mana_options() {
    let p = Player::P0;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Goldspan Dragon", Zone::Hand);
    cast(&mut g, dragon, None);
    settle(&mut g);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(dragon)));
    settle(&mut g);
    assert_eq!(factory_tokens(&g, p, 5302).len(), 1);
    declare(&mut g, dragon);
    settle(&mut g);
    let treasures = factory_tokens(&g, p, 5302);
    assert_eq!(treasures.len(), 2);
    g.state.players[p.index()].mana = [0; 6];
    let blue = [0, 1, 0, 0, 0, 0];
    let double = [0, 2, 0, 0, 0, 0];
    let mut native = g.clone();
    choose(
        &mut native,
        |a| matches!(a,Action::ActivateMana {card,production,..} if *card==treasures[0] && *production==blue),
    );
    assert_eq!(native.state.players[p.index()].mana, blue);
    let grant = Action::AnnounceGrantedManaTemplate {
        source: g.object_ref(treasures[1]),
        grantor: g.object_ref(dragon),
        ability: 0,
        production: double,
    };
    branch(&mut g, grant);
    pay(&mut g);
    if matches!(g.state.pending, Pending::EffectMana { .. }) {
        act(&mut g, Action::ChooseMana { production: double });
    }
    assert_eq!(g.state.players[p.index()].mana, double);
    assert_eq!(factory_tokens(&g, p, 5302).len(), 1);
}

#[test]
fn magda_pumps_other_dwarves_and_turns_five_treasures_into_either_a_dragon_or_an_artifact() {
    let p = Player::P1;
    let mut g = scenario(p);
    let magda = put(&mut g, p, "Magda, Brazen Outlaw", Zone::Battlefield);
    let ally = put(&mut g, p, "Axgard Cavalry", Zone::Battlefield);
    assert_eq!(stats(&g, magda), (2, 1));
    assert_eq!(stats(&g, ally), (3, 2));
    let dragon = put(&mut g, p, "Shivan Dragon", Zone::Library);
    let artifact = put(&mut g, p, "Short Bow", Zone::Library);
    let wrong = put(&mut g, p, "Hill Giant", Zone::Library);
    declare(&mut g, ally);
    settle(&mut g);
    assert_eq!(factory_tokens(&g, p, 5302).len(), 1);
    g.create_tokens(p, Card::from_catalogue_id(5302), 3, false);
    reject(&mut g, activation(magda, 0));
    g.create_tokens(p, Card::from_catalogue_id(5302), 1, false);
    act(&mut g, activation(magda, 0));
    for token in factory_tokens(&g, p, 5302) {
        additional(&mut g, token);
    }
    pay_if_offered(&mut g);
    assert!(factory_tokens(&g, p, 5302).is_empty());
    pass_pair(&mut g);
    reject(&mut g, Action::ChooseSearch { card: wrong });
    for found in [artifact, dragon] {
        let mut b = g.clone();
        act(&mut b, Action::ChooseSearch { card: found });
        act(&mut b, Action::FinishSearch);
        settle(&mut b);
        assert_eq!(b.object_view(found).zone, Zone::Battlefield);
    }
}
