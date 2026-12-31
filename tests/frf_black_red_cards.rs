//! Fate Reforged black and red cards through real declarations, costs and resolution.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if done(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("unreached turn step {:?}", g.state.step);
}
fn attack(g: &mut Game, attackers: &[CardId]) {
    advance(g, |g| g.state.pending == Pending::Attackers);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn dash(g: &Game, id: CardId) -> Action {
    Action::AnnounceDash {
        object: g.object_ref(id),
        face: CastFace::Normal,
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    }
}
fn dashed(g: &mut Game, name: &str) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    let action = dash(g, card);
    act(g, action);
    pay(g);
    settle(g);
    card
}
fn order_triggers(g: &mut Game) {
    for _ in 0..12 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("too many simultaneous triggers");
}

#[test]
fn dash_pays_each_exact_alternative_then_grants_haste_and_returns_at_end_step() {
    for (name, mana, size) in [
        ("Mardu Scout", [0, 0, 0, 1, 0, 1], (3, 1)),
        ("Mardu Strike Leader", [0, 0, 1, 0, 0, 3], (3, 2)),
        ("Mardu Shadowspear", [0, 0, 1, 0, 0, 1], (1, 1)),
        ("Goblin Heelcutter", [0, 0, 0, 1, 0, 2], (3, 2)),
        ("Vaultbreaker", [0, 0, 0, 1, 0, 2], (4, 2)),
        ("Flamerush Rider", [0, 0, 0, 2, 0, 2], (3, 3)),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let mut ordinary = g.clone();
        cast(&mut ordinary, card, None);
        settle(&mut ordinary);
        assert_eq!(stats(&ordinary, card), size, "{name}");
        assert!(!ordinary.keywords(card).contains(Keywords::HASTE), "{name}");
        assert!(ordinary.observe(P).delayed_returns.is_empty());
        let action = dash(&g, card);
        let pip = if mana[2] == 1 { 2 } else { 3 };
        let mut short = mana;
        short[pip] -= 1;
        short[5] += 1;
        g.state.players[0].mana = short;
        reject(&mut g, action.clone());
        g.state.players[0].mana = mana;
        if name == "Mardu Scout" {
            reject(&mut g, Action::AnnounceCast { card });
        }
        act(&mut g, action);
        pay(&mut g);
        let cast = g.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.method, CastMethod::Dash, "{name}");
        assert_eq!(cast.payment, mana, "{name}");
        settle(&mut g);
        assert!(g.keywords(card).contains(Keywords::HASTE), "{name}");
        assert_eq!(
            g.observe(P).delayed_returns[0].returning.object,
            g.object_ref(card)
        );
        advance(&mut g, |g| {
            g.state.step == Step::End && !g.state.stack.is_empty()
        });
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Hand, "{name}");
    }
}

#[test]
fn mardu_attackers_drain_once_and_leave_a_black_warrior_outside_combat() {
    let mut g = scenario(P);
    let leader = dashed(&mut g, "Mardu Strike Leader");
    let spear = dashed(&mut g, "Mardu Shadowspear");
    attack(&mut g, &[leader, spear]);
    order_triggers(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    assert_eq!(g.state.players[0].life, 20);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let warrior = tokens[0];
    assert_eq!(stats(&g, warrior), (2, 1));
    assert!(g.has_subtype(warrior, "Warrior"));
    assert_eq!(g.object_view(warrior).colors, colors::BLACK);
    assert!(!g.object_view(warrior).tapped);
    assert!(!g.state.attackers.iter().any(|a| a.card == warrior));
    advance(&mut g, |g| {
        g.object_view(leader).zone == Zone::Hand && g.object_view(spear).zone == Zone::Hand
    });
    assert!(g.on_battlefield(warrior));
    assert_eq!(g.state.players[1].life, 15);
}

#[test]
fn rider_copies_another_attacker_until_end_of_combat_before_dash_returns_it() {
    let mut g = scenario(P);
    let rider = dashed(&mut g, "Flamerush Rider");
    let donor = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    attack(&mut g, &[rider, donor]);
    reject(&mut g, target(rider));
    reject(&mut g, target(idle));
    act(&mut g, target(donor));
    settle(&mut g);
    let copy = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(copy).card, Card::HillGiant);
    assert!(g.object_view(copy).tapped);
    assert!(g.state.attackers.iter().any(|a| a.card == copy));
    assert_eq!(g.declared_attackers_this_turn(P), 2);
    advance(&mut g, |g| {
        g.state.step == Step::EndCombat && !g.state.stack.is_empty()
    });
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 11);
    assert!(!g.on_battlefield(copy));
    assert!(g.on_battlefield(rider) && g.on_battlefield(donor));
    advance(&mut g, |g| g.object_view(rider).zone == Zone::Hand);
    assert!(g.on_battlefield(donor));
}

#[test]
fn heelcutter_stops_only_the_chosen_blocker_for_the_rest_of_the_turn() {
    let mut g = scenario(P);
    let goblin = dashed(&mut g, "Goblin Heelcutter");
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    attack(&mut g, &[goblin]);
    assert!(g.legal_actions().contains(&target(goblin)));
    act(&mut g, target(bear));
    settle(&mut g);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: bear,
            attacker: goblin,
        },
    );
    assert!(g.legal_actions().contains(&Action::Block {
        blocker: other,
        attacker: goblin
    }));
    assert!(g.keywords(bear).contains(Keywords::CANT_BLOCK));
    advance(&mut g, |g| g.state.active == Q);
    assert!(!g.keywords(bear).contains(Keywords::CANT_BLOCK));
}

#[test]
fn vaultbreaker_offers_a_private_discard_before_drawing_on_attack() {
    let mut g = scenario(P);
    let attacker = dashed(&mut g, "Vaultbreaker");
    let next = put(&mut g, P, "Island", Zone::Library);
    attack(&mut g, &[attacker]);
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);
    let card = put(&mut g, P, "Shock", Zone::Hand);
    passes(&mut g);
    assert_eq!(
        g.observe(P).effect_choice.unwrap().candidates,
        [g.object_ref(card)]
    );
    assert!(g.observe(Q).effect_choice.is_none());
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.object_view(card).zone, Zone::Hand);
    assert_eq!(declined.object_view(next).zone, Zone::Library);
    act(&mut g, Action::Discard { card });
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(next).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

#[test]
fn archfiend_lets_only_the_opponent_keep_up_to_two_at_their_end_step() {
    let mut g = scenario(P);
    let demon = put(&mut g, P, "Archfiend of Depravity", Zone::Battlefield);
    assert!(g.keywords(demon).contains(Keywords::FLYING));
    let victims = ["Bear Cub", "Slippery Bogle", "Grizzly Bears"]
        .map(|n| put(&mut g, Q, n, Zone::Battlefield));
    advance(&mut g, |g| g.state.step == Step::End);
    assert!(g.state.stack.is_empty());
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::End && !g.state.stack.is_empty()
    });
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let wrong = g.object_ref(demon);
    reject(&mut g, Action::ChooseEffectObject { object: wrong });
    for count in 0..=2 {
        let mut branch = g.clone();
        for &id in &victims[..count] {
            let object = branch.object_ref(id);
            act(&mut branch, Action::ChooseEffectObject { object });
        }
        if count < 2 {
            act(&mut branch, Action::FinishEffectChoice);
        }
        settle(&mut branch);
        assert!(branch.on_battlefield(demon));
        for (i, &id) in victims.iter().enumerate() {
            assert_eq!(
                branch.object_view(id).zone,
                if i < count {
                    Zone::Battlefield
                } else {
                    Zone::Graveyard
                }
            );
        }
    }
}

#[test]
fn dark_deal_discards_both_hands_before_each_player_draws_one_fewer() {
    for (own, enemy) in [(0usize, 1usize), (2, 3)] {
        let mut g = scenario(Q);
        let hands = [(Q, own), (P, enemy)].map(|(p, n)| {
            (
                p,
                (0..n)
                    .map(|_| put(&mut g, p, "Swamp", Zone::Hand))
                    .collect::<Vec<_>>(),
            )
        });
        let spell = put(&mut g, Q, "Dark Deal", Zone::Hand);
        cast(&mut g, spell, None);
        passes(&mut g);
        for (p, hand) in &hands {
            for &card in hand {
                assert_eq!(g.actor(), Some(*p));
                assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
                assert!(g.observe(p.other()).objects.iter().all(|o| o.id != card));
                act(&mut g, Action::Discard { card });
            }
        }
        settle(&mut g);
        for (p, hand) in hands {
            assert!(
                hand.iter()
                    .all(|&id| g.object_view(id).zone == Zone::Graveyard)
            );
            assert_eq!(
                g.state.players[p.index()].cards_drawn_this_turn as usize,
                hand.len().saturating_sub(1)
            );
        }
    }
}

#[test]
fn grave_strength_counts_old_and_new_creature_cards_after_milling() {
    let mut g = scenario(P);
    let bearer = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let top =
        ["Bear Cub", "Island", "Grizzly Bears"].map(|name| put(&mut g, P, name, Zone::Library));
    let spell = put(&mut g, P, "Grave Strength", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(bearer)));
    let mut stale = g.clone();
    stale.move_object(bearer, Zone::Exile);
    settle(&mut stale);
    assert!(
        top.iter()
            .all(|&id| stale.object_view(id).zone == Zone::Library)
    );
    settle(&mut g);
    assert!(
        top.iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
    assert_eq!(g.counter_count(bearer, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, bearer), (5, 5));
}

#[test]
fn executioner_and_opponent_choose_their_own_sacrifices_before_either_dies() {
    let mut g = scenario(P);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let giant = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let source = put(&mut g, P, "Merciless Executioner", Zone::Hand);
    cast(&mut g, source, None);
    passes(&mut g);
    passes(&mut g);
    let ours = Action::Sacrifice {
        object: g.object_ref(source),
    };
    let theirs = Action::Sacrifice {
        object: g.object_ref(giant),
    };
    reject(&mut g, theirs.clone());
    act(&mut g, ours);
    assert_eq!(g.actor(), Some(Q));
    assert!(g.on_battlefield(source));
    act(&mut g, theirs);
    settle(&mut g);
    assert!(g.on_battlefield(bear));
    for id in [source, giant] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
}

fn turn_up(g: &mut Game, id: CardId) {
    let identity = g.object_ref(id);
    choose(
        g,
        |a| matches!(a, Action::BeginFaceUp { object, .. } if *object == identity),
    );
    choose(g, |a| matches!(a, Action::PayFaceUp { .. }));
    assert_eq!(g.object_ref(id), identity);
}

#[test]
fn conscription_manifests_only_the_chosen_players_creatures_under_our_control() {
    let mut g = scenario(Q);
    let cards = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    let instant = put(&mut g, P, "Shock", Zone::Graveyard);
    let own = put(&mut g, Q, "Serra Angel", Zone::Graveyard);
    let spell = put(&mut g, Q, "Ghastly Conscription", Zone::Hand);
    let mut ours = g.clone();
    cast(&mut ours, spell, Some(Target::Player(Q)));
    settle(&mut ours);
    assert_eq!(
        ours.observe(Q).face_down_permanents[0].underlying,
        Card::from_name("Serra Angel")
    );
    cast(&mut g, spell, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.object_view(instant).zone, Zone::Graveyard);
    assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    let private = g.observe(Q).face_down_permanents;
    assert_eq!(private.len(), 2);
    for row in g.observe(P).face_down_permanents {
        assert_eq!(row.underlying, None);
        assert_eq!(row.cause, FaceDownCause::Manifest);
        assert!(!cards.contains(&row.object.card));
        let v = g.object_view(row.object.card);
        assert_eq!((v.owner, v.controller), (P, Q));
        assert_eq!(stats(&g, v.id), (2, 2));
    }
    let giant = private
        .iter()
        .find(|r| r.underlying == Some(Card::HillGiant))
        .unwrap()
        .object
        .card;
    turn_up(&mut g, giant);
    assert_eq!(stats(&g, giant), (3, 3));
    assert_eq!(g.object_view(giant).controller, Q);
}

#[test]
fn rageform_attaches_after_entry_and_gives_double_strike_to_both_faces() {
    let mut g = scenario(P);
    let top = put(&mut g, P, "Hill Giant", Zone::Library);
    let form = put(&mut g, P, "Rageform", Zone::Hand);
    cast(&mut g, form, None);
    passes(&mut g);
    assert!(!g.has_subtype(form, "Aura"));
    assert_eq!(g.object_view(top).zone, Zone::Library);
    let mut gone = g.clone();
    gone.move_object(form, Zone::Graveyard);
    settle(&mut gone);
    assert!(gone.on_battlefield(top));
    assert!(!gone.keywords(top).contains(Keywords::DOUBLE_STRIKE));
    settle(&mut g);
    assert!(g.has_subtype(form, "Aura"));
    assert_eq!(g.object_view(form).attached_to, Some(g.object_ref(top)));
    assert_eq!(stats(&g, top), (2, 2));
    assert!(g.keywords(top).contains(Keywords::DOUBLE_STRIKE));
    turn_up(&mut g, top);
    assert_eq!(stats(&g, top), (3, 3));
    assert!(g.keywords(top).contains(Keywords::DOUBLE_STRIKE));
    g.move_object(top, Zone::Exile);
    g.state_based_actions();
    assert_eq!(g.object_view(form).zone, Zone::Graveyard);
}

#[test]
fn priest_taps_and_sacrifices_another_creature_before_manifesting() {
    let mut g = scenario(P);
    let priest = put(&mut g, P, "Qarsi High Priest", Zone::Battlefield);
    let top = put(&mut g, P, "Hill Giant", Zone::Library);
    reject(&mut g, activation(priest));
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.objects[priest as usize].summoning_sick = true;
    reject(&mut g, activation(priest));
    g.state.objects[priest as usize].summoning_sick = false;
    g.state.players[0].mana = [0, 0, 1, 0, 0, 1];
    act(&mut g, activation(priest));
    let cost = |id| Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    };
    let (bad, good) = (cost(priest), cost(bear));
    reject(&mut g, bad);
    act(&mut g, good);
    pay(&mut g);
    assert!(g.object_view(priest).tapped);
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(g.object_view(top).zone, Zone::Library);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(stats(&g, top), (2, 2));
    assert_eq!(
        g.observe(P).face_down_permanents[0].underlying,
        Some(Card::HillGiant)
    );
    assert_eq!(g.observe(Q).face_down_permanents[0].underlying, None);
}

fn delve(g: &mut Game, card: CardId, fuel: &[CardId], black: u32) {
    g.state.players[P.index()].mana = [0, 0, black, 0, 0, 0];
    act(g, Action::AnnounceCast { card });
    act(g, Action::BeginDelve);
    act(g, Action::ChooseCastCost { clause: 0 });
    for &id in fuel {
        let object = g.object_ref(id);
        act(g, Action::ChooseDelver { object });
    }
    pay(g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
}

#[test]
fn muckdraggers_return_only_a_surviving_creature_after_paying_delve() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Sibsig Muckdraggers", Zone::Hand);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    let land = put(&mut g, P, "Swamp", Zone::Graveyard);
    let fuel: Vec<_> = (0..8)
        .map(|_| put(&mut g, P, "Bear Cub", Zone::Graveyard))
        .collect();
    let mut none = g.clone();
    delve(&mut none, source, &fuel, 1);
    settle(&mut none);
    assert!(none.on_battlefield(source));
    assert_eq!(none.hand_count(P), 0);
    let remaining = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
    delve(&mut g, source, &fuel, 1);
    passes(&mut g);
    for bad in [fuel[0], enemy, land] {
        reject(&mut g, target(bad));
    }
    act(&mut g, target(remaining));
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 6));
    assert_eq!(g.object_view(remaining).zone, Zone::Hand);
}

#[test]
fn soulflayer_keeps_all_listed_keywords_only_from_paid_creatures() {
    for (names, expected) in [
        (
            [
                "Vampire Nighthawk",
                "Fervent Champion",
                "Carnage Tyrant",
                "Kor Blademaster",
            ],
            Keywords::FLYING
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::LIFELINK)
                .union(Keywords::FIRST_STRIKE)
                .union(Keywords::HASTE)
                .union(Keywords::HEXPROOF)
                .union(Keywords::TRAMPLE)
                .union(Keywords::DOUBLE_STRIKE),
        ),
        (
            [
                "Serra Angel",
                "Giant Spider",
                "Hazoret the Fervent",
                "Two-Headed Zombie",
            ],
            Keywords::FLYING
                .union(Keywords::VIGILANCE)
                .union(Keywords::REACH)
                .union(Keywords::INDESTRUCTIBLE)
                .union(Keywords::HASTE),
        ),
        (
            [
                "Skyclave Relic",
                "Aethersphere Harvester",
                "Shock",
                "Forest",
            ],
            Keywords::NONE,
        ),
    ] {
        let mut g = scenario(P);
        let creature = put(&mut g, P, "Soulflayer", Zone::Hand);
        let not_paid = put(&mut g, P, "Vampire Nighthawk", Zone::Graveyard);
        let fuel = names.map(|name| put(&mut g, P, name, Zone::Graveyard));
        delve(&mut g, creature, &fuel, 2);
        g.move_object(fuel[0], Zone::Hand);
        settle(&mut g);
        assert_eq!(g.object_view(not_paid).zone, Zone::Graveyard);
        assert_eq!(stats(&g, creature), (4, 4));
        assert_eq!(g.keywords(creature), expected, "{names:?}");
        g.move_object(creature, Zone::Exile);
        g.move_object(creature, Zone::Battlefield);
        assert_eq!(g.keywords(creature), Keywords::NONE);
    }
}
