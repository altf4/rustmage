use super::*;

#[test]
fn cudgels_count_their_own_resolutions_and_eater_inherits_its_dead_bearers_keywords() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let cudgels = put(&mut g, p, "Bronze Cudgels", Zone::Battlefield);
    act(&mut g, activation(cudgels, 0));
    finish_payment(&mut g);
    settle(&mut g);
    act(&mut g, activation(cudgels, 1));
    choose_card(&mut g, bear);
    finish_payment(&mut g);
    settle(&mut g);
    act(&mut g, activation(cudgels, 0));
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 2));
    let eater = put(&mut g, p, "Eater of Virtue", Zone::Battlefield);
    let flier = put(&mut g, p, "Vampire Nighthawk", Zone::Battlefield);
    assert!(g.attach_equipment(g.object_ref(eater), g.object_ref(flier)));
    g.move_object(flier, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(flier).zone, Zone::Exile);
    act(&mut g, activation(eater, 0));
    choose_card(&mut g, bear);
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, bear), (6, 2));
    assert!(
        g.keywords(bear).contains(
            Keywords::FLYING
                .union(Keywords::LIFELINK)
                .union(Keywords::DEATHTOUCH)
        )
    );
    g.move_object(flier, Zone::Hand);
    assert!(!g.keywords(bear).contains(Keywords::FLYING));
}

#[test]
fn kunai_gives_the_bearer_an_ability_and_deals_its_own_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let kunai = put(&mut g, p, "Ninja's Kunai", Zone::Battlefield);
    let bearer = put(&mut g, p, "Vampire Nighthawk", Zone::Battlefield);
    act(&mut g, activation(kunai, 1));
    choose_card(&mut g, bearer);
    finish_payment(&mut g);
    settle(&mut g);
    let grantor = g.object_ref(kunai);
    act(
        &mut g,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    finish_payment(&mut g);
    assert!(g.object_view(bearer).tapped);
    assert_eq!(g.object_view(kunai).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!([g.state.players[0].life, g.state.players[1].life], [20, 17]);
}

#[test]
fn bankbuster_enters_with_three_charges_and_its_last_payment_creates_the_two_factories() {
    let p = Player::P1;
    let mut g = scenario(p);
    let v = enter(&mut g, p, "Reckoner Bankbuster");
    settle(&mut g);
    assert_eq!(g.counter_count(v, CounterKind::Charge), 3);
    let hand = g.hand_count(p);
    for remaining in (0..3).rev() {
        g.state.objects[v as usize].tapped = false;
        act(
            &mut g,
            Action::AnnounceActivate {
                card: v,
                ability: 0,
                counter_payment: Counters::of(CounterKind::Charge, 1),
            },
        );
        finish_payment(&mut g);
        assert_eq!(g.counter_count(v, CounterKind::Charge), remaining);
        settle(&mut g);
        for factory in ["@token/neo-pilot", "@token/b60f6cd3b44b22bd289fe4e2"] {
            assert_eq!(
                card_count(&g, p, factory, Zone::Battlefield),
                usize::from(remaining == 0)
            );
        }
    }
    assert_eq!(g.hand_count(p), hand + 3);
}

#[test]
fn mechtitan_consumes_five_different_artifacts_and_returns_only_the_contributors() {
    let p = Player::P0;
    let mut g = scenario(p);
    let v = put(&mut g, p, "Mechtitan Core", Zone::Battlefield);
    let parts = [
        "Combat Courier",
        "Brute Suit",
        "Gingerbrute",
        "Reckoner Bankbuster",
    ]
    .map(|n| put(&mut g, p, n, Zone::Battlefield));
    act(&mut g, activation(v, 0));
    if g.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut g, Action::BeginOrderedCosts);
    }
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        let clause = g
            .observe(p)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|c| c.clause == CastCostClause::Additional)
            .unwrap() as u16;
        act(&mut g, Action::ChooseCastCost { clause });
    }
    for id in parts {
        let object = g.object_ref(id);
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    while g.state.announcing.is_some() {
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g)
        } else {
            choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }))
        }
    }
    settle(&mut g);
    let token = g
        .state
        .objects
        .iter()
        .position(|o| o.zone == Zone::Battlefield && o.card == Card::from_catalogue_id(7504))
        .unwrap() as CardId;
    assert_eq!(stats(&g, token), (10, 10));
    g.move_object(token, Zone::Exile);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(v).zone, Zone::Exile);
    for id in parts {
        assert!(g.on_battlefield(id) && g.object_view(id).tapped);
    }
}

#[test]
fn puppet_adjusts_different_kinds_and_mirror_box_counts_other_creatures_with_the_same_name() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    g.add_counter(bear, CounterKind::Stun, 1);
    enter(&mut g, p, "Dramatist's Puppet");
    choose_card(&mut g, bear);
    pair(&mut g);
    let target = g.object_ref(bear);
    act(
        &mut g,
        Action::AdjustTargetCounter {
            target,
            counter: CounterKind::PlusOne,
            add: true,
        },
    );
    act(
        &mut g,
        Action::AdjustTargetCounter {
            target,
            counter: CounterKind::Stun,
            add: false,
        },
    );
    settle(&mut g);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 2);
    assert_eq!(g.counter_count(bear, CounterKind::Stun), 0);
    put(&mut g, p, "Mirror Box", Zone::Battlefield);
    let twin = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&g, bear), (5, 5));
    assert_eq!(stats(&g, twin), (3, 3));
    let legendary = put(&mut g, p, "Alesha, Who Laughs at Fate", Zone::Battlefield);
    put(&mut g, p, "Alesha, Who Laughs at Fate", Zone::Battlefield);
    g.give_priority();
    g.prepare_triggers();
    assert!(matches!(g.state.pending, Pending::Priority));
    assert_eq!(stats(&g, legendary), (4, 4));
}

#[test]
fn network_terminal_loots_with_another_artifact_and_containment_construct_can_play_the_discard() {
    let p = Player::P0;
    let mut g = scenario(p);
    let terminal = put(&mut g, p, "Network Terminal", Zone::Battlefield);
    let construct = put(&mut g, p, "Containment Construct", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Hand);
    act(&mut g, activation(terminal, 1));
    if g.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut g, Action::BeginOrderedCosts);
    }
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        let clause = g
            .observe(p)
            .cast_costs
            .unwrap()
            .clauses
            .iter()
            .position(|c| c.clause == CastCostClause::Additional)
            .unwrap() as u16;
        act(&mut g, Action::ChooseCastCost { clause });
    }
    let object = g.object_ref(construct);
    act(&mut g, Action::ChooseAdditionalCost { object });
    while g.state.announcing.is_some() {
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        } else {
            choose(&mut g, |a| matches!(a, Action::ChooseCastCost { .. }));
        }
    }
    assert!(g.object_view(construct).tapped && g.object_view(terminal).tapped);
    pair(&mut g);
    act(&mut g, Action::Discard { card: land });
    pair(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    act(&mut g, Action::PlayLand { card: land });
    assert!(g.on_battlefield(land));
}

#[test]
fn patchwork_has_ward_and_grows_only_for_an_artifact_spell_its_controller_casts() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bot = put(&mut g, p, "Patchwork Automaton", Zone::Battlefield);
    let equipment = put(&mut g, p, "Bronze Cudgels", Zone::Hand);
    cast(&mut g, equipment, None);
    settle(&mut g);
    assert_eq!(stats(&g, bot), (2, 2));
    let opposed = put(&mut g, p.other(), "Unsummon", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, opposed, Some(Target::Card(bot)));
    pair(&mut g);
    assert_eq!(
        g.observe(p.other())
            .resolution_payment
            .unwrap()
            .cost
            .generic,
        2
    );
    act(&mut g, Action::DeclineResolutionMana);
    assert!(g.on_battlefield(bot));
}

#[test]
fn reito_mills_the_target_player_and_bottoms_a_card_in_either_graveyard() {
    let p = Player::P0;
    let mut g = scenario(p);
    let sentinel = enter(&mut g, p, "Reito Sentinel");
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    settle(&mut g);
    assert!(g.keywords(sentinel).contains(Keywords::DEFENDER));
    assert_eq!(card_count(&g, p.other(), "Forest", Zone::Graveyard), 3);
    let id = g
        .state
        .objects
        .iter()
        .position(|o| o.owner == p.other() && o.zone == Zone::Graveyard)
        .unwrap() as CardId;
    act(&mut g, activation(sentinel, 0));
    choose_card(&mut g, id);
    finish_payment(&mut g);
    settle(&mut g);
    assert_eq!(
        g.state.players[p.other().index()].library.first(),
        Some(&id)
    );
}

#[test]
fn unrelated_ability_loss_preserves_katana_and_cuff_bearer_bonuses() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let unrelated = put(&mut g, p.other(), "Network Disruptor", Zone::Battlefield);
    for name in ["Ancestral Katana", "Webspinner Cuff"] {
        let equipment = put(&mut g, p, name, Zone::Battlefield);
        act(&mut g, activation(equipment, 0));
        choose_card(&mut g, bearer);
        finish_payment(&mut g);
        settle(&mut g);
    }
    assert_eq!(stats(&g, bearer), (5, 7));
    assert!(g.keywords(bearer).contains(Keywords::REACH));
    assert!(g.keywords(unrelated).contains(Keywords::FLYING));
    let compleation = put(&mut g, p, "Tamiyo's Compleation", Zone::Hand);
    cast(&mut g, compleation, Some(Target::Card(unrelated)));
    settle(&mut g);
    assert!(!g.keywords(unrelated).contains(Keywords::FLYING));
    assert_eq!(stats(&g, bearer), (5, 7));
    assert!(g.keywords(bearer).contains(Keywords::REACH));
    g.move_object(compleation, Zone::Hand);
    assert!(g.keywords(unrelated).contains(Keywords::FLYING));
    assert_eq!(stats(&g, bearer), (5, 7));
}
