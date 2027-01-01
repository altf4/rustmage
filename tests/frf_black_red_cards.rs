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

fn copy_opponents_trigger(g: &mut Game) {
    assert_eq!(g.actor(), Some(P));
    let trigger = g.state.stack.last().unwrap();
    assert_eq!(trigger.controller, Q);
    let target = Target::Stack(trigger.id);
    let card = put(g, P, "Return the Favor", Zone::Hand);
    g.state.players[P.index()].mana = [0, 0, 0, 2, 0, 1];
    act(g, Action::AnnounceCast { card });
    act(g, Action::ChooseMode { mode: 0 });
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
    passes(g);
}

#[test]
fn copied_archfiend_still_makes_the_active_player_choose_and_sacrifice() {
    let mut g = scenario(P);
    let demon = put(&mut g, Q, "Archfiend of Depravity", Zone::Battlefield);
    let [first, second, third] = ["Bear Cub", "Grizzly Bears", "Hill Giant"]
        .map(|name| put(&mut g, P, name, Zone::Battlefield));
    advance(&mut g, |g| g.state.step == Step::End);
    copy_opponents_trigger(&mut g);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, P);
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::EffectChoice { player: P });
    let object = g.object_ref(demon);
    reject(&mut g, Action::ChooseEffectObject { object });
    for card in [first, second] {
        let object = g.object_ref(card);
        act(&mut g, Action::ChooseEffectObject { object });
    }
    assert_eq!(g.object_view(third).zone, Zone::Graveyard);
    assert!(g.on_battlefield(first) && g.on_battlefield(second));
    passes(&mut g);
    assert_eq!(g.state.pending, Pending::EffectChoice { player: P });
    act(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    assert!(g.on_battlefield(demon));
}

#[test]
fn copied_citadel_siege_dragons_can_retarget_only_the_active_players_creatures() {
    let mut g = scenario(Q);
    let [first, second] =
        ["Bear Cub", "Grizzly Bears"].map(|name| put(&mut g, P, name, Zone::Battlefield));
    let rival = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let siege = put(&mut g, Q, "Citadel Siege", Zone::Hand);
    cast(&mut g, siege, None);
    passes(&mut g);
    act(
        &mut g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::NamedMode(1),
        },
    );
    settle(&mut g);
    advance(&mut g, |g| {
        g.state.active == P && g.state.step == Step::BeginCombat
    });
    act(&mut g, target(first));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    copy_opponents_trigger(&mut g);
    assert_eq!(g.state.pending, Pending::Retarget { player: P });
    let retarget = |id| Action::SetStackTarget {
        index: 0,
        target: Target::Card(id),
    };
    reject(&mut g, retarget(rival));
    let mut inherited = g.clone();
    act(&mut inherited, Action::FinishStackTargets);
    passes(&mut inherited);
    assert!(inherited.object_view(first).tapped);
    assert!(!inherited.object_view(second).tapped);
    act(&mut g, retarget(second));
    act(&mut g, Action::FinishStackTargets);
    passes(&mut g);
    assert!(!g.object_view(first).tapped);
    assert!(g.object_view(second).tapped);
    settle(&mut g);
    assert!(g.object_view(first).tapped);
    assert!(!g.object_view(rival).tapped);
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

#[test]
fn arcbond_repeats_at_the_damaged_creatures_direction_including_a_lethal_hit() {
    let mut g = scenario(P);
    let hawk = put(&mut g, Q, "Vampire Nighthawk", Zone::Battlefield);
    let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let bond = put(&mut g, P, "Arcbond", Zone::Hand);
    cast(&mut g, bond, Some(Target::Card(hawk)));
    settle(&mut g);
    for (first, life) in [(true, (18, 24)), (false, (16, 26))] {
        let hit = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, hit, Some(Target::Card(hawk)));
        passes(&mut g);
        assert_eq!(g.state.stack.last().unwrap().controller, P);
        assert_eq!(g.on_battlefield(hawk), first);
        settle(&mut g);
        // The opposing Nighthawk is the lifelink and deathtouch source.
        assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
        assert_eq!((g.state.players[0].life, g.state.players[1].life), life);
        if first {
            assert_eq!(g.object_view(hawk).damage, 2);
        }
    }
}

#[test]
fn dragonrage_counts_and_grants_only_to_current_attackers_through_cleanup() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let other = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    attack(&mut g, &[attacker, other]);
    let card = put(&mut g, P, "Dragonrage", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 2];
    cast(&mut g, card, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0, 0, 0, 2, 0, 0]);
    let grants = g.observe(P).self_granted_abilities.unwrap();
    assert_eq!(grants.len(), 2);
    let grant = |source| Action::AnnounceSelfGrantedAbility {
        source,
        grant_timestamp: grants[0].timestamp,
        counter_payment: Counters::default(),
    };
    let wrong = grant(g.object_ref(idle));
    reject(&mut g, wrong);
    for id in [attacker, other] {
        let action = grant(g.object_ref(id));
        act(&mut g, action);
        pay(&mut g);
        settle(&mut g);
    }
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, attacker), (4, 3));
    assert_eq!(stats(&g, other), (3, 2));
    advance(&mut g, |g| g.state.step == Step::Main2);
    g.state.players[0].mana[3] = 1;
    assert!(g.legal_actions().contains(&grant(g.object_ref(attacker))));
    advance(&mut g, |g| g.state.active == Q);
    assert_eq!(stats(&g, attacker), (3, 3));
    assert!(g.observe(P).self_granted_abilities.is_none());
}

#[test]
fn mob_rule_selects_the_power_band_at_resolution_and_readies_both_teams() {
    for mode in [0, 1] {
        let mut g = scenario(P);
        let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let small = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let large = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        for id in [own, small, large] {
            g.state.objects[id as usize].tapped = true;
        }
        let card = put(&mut g, P, "Mob Rule", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        act(&mut g, Action::ChooseMode { mode });
        pay(&mut g);
        g.add_counter(large, CounterKind::PlusOne, 1);
        settle(&mut g);
        for id in [own, small, large] {
            let hit = (mode == 0) == (id == large);
            assert_eq!(
                g.object_view(id).controller,
                if hit || id == own { P } else { Q }
            );
            assert_eq!(g.object_view(id).tapped, !hit);
            assert_eq!(g.keywords(id).contains(Keywords::HASTE), hit);
        }
        advance(&mut g, |g| g.state.active == Q);
        for id in [small, large] {
            assert_eq!(g.object_view(id).controller, Q);
            assert!(!g.keywords(id).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn defector_draws_before_donating_only_the_original_permanent_during_its_controllers_turn() {
    let mut wrong = scenario(Q);
    let card = put(&mut wrong, P, "Humble Defector", Zone::Battlefield);
    act(&mut wrong, Action::Pass);
    assert_eq!(wrong.actor(), Some(P));
    reject(&mut wrong, activation(card));

    let mut g = scenario(P);
    let source = put(&mut g, P, "Humble Defector", Zone::Battlefield);
    advance(&mut g, |g| g.state.step == Step::BeginCombat);
    act(&mut g, activation(source));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert!(g.object_view(source).tapped);
    assert_eq!(g.object_view(source).controller, P);
    let mut blink = g.clone();
    blink.move_object(source, Zone::Exile);
    blink.move_object(source, Zone::Battlefield);
    settle(&mut blink);
    assert_eq!(blink.hand_count(P), 2);
    assert_eq!(blink.object_view(source).controller, P);
    settle(&mut g);
    assert_eq!((g.hand_count(P), g.hand_count(Q)), (2, 0));
    assert_eq!(g.object_view(source).controller, Q);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    assert_eq!(g.object_view(source).controller, Q);
    assert!(g.legal_actions().contains(&activation(source)));
}

#[test]
fn shockmaw_hits_only_the_damaged_players_creatures_after_combat_damage() {
    let mut g = scenario(Q);
    let dragon = put(&mut g, Q, "Shockmaw Dragon", Zone::Battlefield);
    let friendly = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let small = put(&mut g, P, "Mardu Shadowspear", Zone::Battlefield);
    assert!(g.keywords(dragon).contains(Keywords::FLYING));
    attack(&mut g, &[dragon]);
    advance(&mut g, |g| !g.state.stack.is_empty());
    assert_eq!(g.state.players[0].life, 16);
    assert_eq!(g.object_view(enemy).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(small).zone, Zone::Graveyard);
    assert_eq!(g.object_view(enemy).damage, 1);
    assert_eq!(g.object_view(friendly).damage, 0);
    assert_eq!(g.object_view(dragon).damage, 0);
    assert_eq!(g.state.players[0].life, 16);
}

#[test]
fn wild_slash_checks_ferocious_before_its_own_damage_and_only_on_resolution() {
    for power in [3, 4] {
        let mut g = scenario(P);
        let walker = put(&mut g, Q, "The Wanderer", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 5);
        let giant = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let target = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let slash = put(&mut g, P, "Wild Slash", Zone::Hand);
        cast(&mut g, slash, Some(Target::Card(target)));
        if power == 4 {
            g.add_counter(giant, CounterKind::PlusOne, 1);
        }
        let mut stale = g.clone();
        stale.move_object(target, Zone::Exile);
        settle(&mut stale);
        settle(&mut g);
        assert_eq!(g.on_battlefield(target), power == 3);
        for (game, life) in [(&mut stale, 20), (&mut g, if power == 4 { 18 } else { 20 })] {
            let hit = put(game, P, "Shock", Zone::Hand);
            cast(game, hit, Some(Target::Player(Q)));
            settle(game);
            assert_eq!(game.state.players[1].life, life);
        }
        advance(&mut g, |g| {
            g.state.active == Q && g.state.step == Step::Main1
        });
        let hit = put(&mut g, Q, "Shock", Zone::Hand);
        g.state.players[1].mana[3] = 1;
        cast(&mut g, hit, Some(Target::Player(Q)));
        settle(&mut g);
        assert_eq!(g.state.players[1].life, if power == 4 { 18 } else { 20 });
    }
}

fn pay_hybrid_activation(g: &mut Game, source: CardId, payment: Mana) {
    g.state.players[0].mana = payment;
    act(g, activation(source));
    choose(g, |a| matches!(a, Action::ChooseActivationCost { .. }));
    act(g, Action::PayCosts { payment });
    assert_eq!(g.state.players[0].mana, [0; 6]);
}

const GREEN_BLUE: [Mana; 3] = [[0, 0, 0, 0, 2, 2], [0, 1, 0, 0, 1, 2], [0, 2, 0, 0, 0, 2]];

#[test]
fn hordechief_drains_per_attacker_and_chooses_the_opposing_creatures_blocks() {
    for payment in [[0, 0, 0, 2, 0, 3], [1, 0, 0, 1, 0, 3], [2, 0, 0, 0, 0, 3]] {
        let mut g = scenario(P);
        let chief = put(&mut g, P, "Brutal Hordechief", Zone::Battlefield);
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        g.state.players[0].mana = [0, 0, 0, 1, 0, 4];
        reject(&mut g, activation(chief));
        pay_hybrid_activation(&mut g, chief, payment);
        settle(&mut g);
        let late = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        attack(&mut g, &[chief, bear]);
        order_triggers(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!((g.state.players[0].life, g.state.players[1].life), (22, 18));
        passes(&mut g);
        assert_eq!(g.actor(), Some(P));
        reject(&mut g, Action::FinishBlockers);
        act(
            &mut g,
            Action::Block {
                blocker: late,
                attacker: bear,
            },
        );
        reject(&mut g, Action::FinishBlockers);
        act(
            &mut g,
            Action::Block {
                blocker: other,
                attacker: chief,
            },
        );
        assert!(g.observe(Q).blocks.is_empty());
        act(&mut g, Action::FinishBlockers);
        assert_eq!(g.observe(Q).blocks, [(late, bear), (other, chief)]);
        assert_eq!(g.object_view(late).controller, Q);
    }
}

#[test]
fn alesha_targets_before_the_optional_payment_and_returns_a_small_attacker() {
    let mut g = scenario(P);
    let alesha = put(&mut g, P, "Alesha, Who Smiles at Death", Zone::Battlefield);
    assert!(g.keywords(alesha).contains(Keywords::FIRST_STRIKE));
    let large = put(&mut g, P, "Hill Giant", Zone::Graveyard);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let spear = put(&mut g, P, "Mardu Shadowspear", Zone::Graveyard);
    attack(&mut g, &[alesha]);
    reject(&mut g, target(large));
    reject(&mut g, target(enemy));
    assert!(g.legal_actions().contains(&target(bear)));
    act(&mut g, target(spear));
    let mut stale = g.clone();
    stale.move_object(spear, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.state.attackers.len(), 1);
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.object_view(spear).zone, Zone::Graveyard);
    for payment in [[2, 0, 0, 0, 0, 0], [1, 0, 1, 0, 0, 0], [0, 0, 2, 0, 0, 0]] {
        let mut paid = g.clone();
        paid.state.players[0].mana = payment;
        act(&mut paid, Action::PayResolutionMana { payment });
        settle(&mut paid);
        assert_eq!(paid.state.players[0].mana, [0; 6]);
        assert!(paid.object_view(spear).tapped);
        assert!(paid.state.attackers.iter().any(|a| a.card == spear));
        assert_eq!(paid.declared_attackers_this_turn(P), 1);
        assert_eq!(paid.state.players[1].life, 20);
    }
}

#[test]
fn shaman_rewards_each_dealer_then_draws_for_current_four_power_creatures() {
    let mut g = scenario(P);
    let shaman = put(&mut g, P, "Shaman of the Great Hunt", Zone::Hand);
    cast(&mut g, shaman, None);
    settle(&mut g);
    assert!(g.keywords(shaman).contains(Keywords::HASTE));
    let ally = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Serra Angel", Zone::Battlefield);
    attack(&mut g, &[shaman, ally]);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[1].life, 13);
    for id in [shaman, ally] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    for id in [idle, enemy] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
    }
    for payment in GREEN_BLUE {
        let mut paid = g.clone();
        pay_hybrid_activation(&mut paid, shaman, payment);
        let mut lost = paid.clone();
        lost.move_object(shaman, Zone::Graveyard);
        settle(&mut lost);
        settle(&mut paid);
        assert_eq!(paid.hand_count(P), 2);
        assert_eq!(lost.hand_count(P), 1);
    }
}

#[test]
fn tasigur_mills_then_the_opponent_returns_a_nonland_from_the_whole_graveyard() {
    let mut g = scenario(P);
    let tasigur = put(&mut g, P, "Tasigur, the Golden Fang", Zone::Hand);
    let fuel = [0; 5].map(|_| put(&mut g, P, "Forest", Zone::Graveyard));
    delve(&mut g, tasigur, &fuel, 1);
    settle(&mut g);
    assert_eq!(stats(&g, tasigur), (4, 5));
    let mut empty = g.clone();
    pay_hybrid_activation(&mut empty, tasigur, GREEN_BLUE[0]);
    settle(&mut empty);
    assert_eq!(empty.hand_count(P), 0);
    assert_eq!(empty.state.players[0].library.len(), 6);
    let old = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let foreign = put(&mut g, Q, "Opt", Zone::Graveyard);
    let land = put(&mut g, P, "Island", Zone::Library);
    let new = put(&mut g, P, "Shock", Zone::Library);
    for payment in GREEN_BLUE {
        let mut paid = g.clone();
        pay_hybrid_activation(&mut paid, tasigur, payment);
        passes(&mut paid);
        assert_eq!(paid.actor(), Some(Q));
        assert_eq!(paid.object_view(new).zone, Zone::Graveyard);
        assert_eq!(paid.object_view(land).zone, Zone::Graveyard);
        let select = |id| Action::SelectGraveyardReturn {
            object: paid.object_ref(id),
        };
        let [bad_land, bad_opponent, previous, milled] = [land, foreign, old, new].map(select);
        reject(&mut paid, bad_land);
        reject(&mut paid, bad_opponent);
        reject(&mut paid, Action::DeclineEffectPayment);
        for (action, chosen, left) in [(previous, old, new), (milled, new, old)] {
            let mut branch = paid.clone();
            act(&mut branch, action);
            settle(&mut branch);
            assert_eq!(branch.object_view(chosen).zone, Zone::Hand);
            assert_eq!(branch.object_view(left).zone, Zone::Graveyard);
            assert_eq!(branch.hand_count(Q), 0);
        }
    }
}

fn siege(g: &mut Game, name: &str, mode: u16) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    cast(g, card, None);
    passes(g);
    act(
        g,
        Action::ChooseEntryValue {
            value: EntryChoiceValue::NamedMode(mode),
        },
    );
    settle(g);
    assert_eq!(g.object_view(card).active_entry_mode, Some(mode));
    card
}

fn next_upkeep(g: &mut Game) {
    advance(g, |g| g.state.active == Q && g.state.step == Step::Upkeep);
    assert!(g.state.stack.is_empty());
    advance(g, |g| g.state.active == P && g.state.step == Step::Upkeep);
}

#[test]
fn palace_siege_returns_a_creature_or_drains_only_on_its_controllers_upkeep() {
    for mode in [0, 1] {
        let mut g = scenario(P);
        let bear = put(&mut g, P, "Bear Cub", Zone::Graveyard);
        let land = put(&mut g, P, "Island", Zone::Graveyard);
        let enemy = put(&mut g, Q, "Hill Giant", Zone::Graveyard);
        siege(&mut g, "Palace Siege", mode);
        next_upkeep(&mut g);
        if mode == 0 {
            reject(&mut g, target(land));
            reject(&mut g, target(enemy));
            act(&mut g, target(bear));
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(bear).zone,
            if mode == 0 {
                Zone::Hand
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(
            (g.state.players[0].life, g.state.players[1].life),
            if mode == 0 { (20, 20) } else { (22, 18) }
        );
    }
}

#[test]
fn outpost_khans_allows_one_exact_land_or_paid_spell_that_turn() {
    for name in ["Mountain", "Bear Cub"] {
        let mut g = scenario(P);
        let source = siege(&mut g, "Outpost Siege", 0);
        let top = put(&mut g, P, name, Zone::Library);
        let unrelated = put(&mut g, P, name, Zone::Exile);
        next_upkeep(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Exile);
        let play = |card| {
            if name == "Mountain" {
                Action::PlayLand { card }
            } else {
                Action::AnnounceExile { card }
            }
        };
        g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
        reject(&mut g, play(top));
        advance(&mut g, |g| g.state.step == Step::Main1);
        g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
        g.move_object(source, Zone::Graveyard);
        reject(&mut g, play(unrelated));
        let mut expired = g.clone();
        expired.finish_cleanup();
        assert!(expired.observe(P).exile_permissions.is_empty());
        act(&mut g, play(top));
        if name == "Bear Cub" {
            pay(&mut g);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            settle(&mut g);
        }
        assert_eq!(g.object_view(top).zone, Zone::Battlefield);
    }
}

#[test]
fn outpost_dragons_sees_a_dash_return_and_departures_with_the_siege() {
    let mut g = scenario(P);
    let source = siege(&mut g, "Outpost Siege", 1);
    let dashed = dashed(&mut g, "Mardu Scout");
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let mut returned = g.clone();
    advance(&mut returned, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    assert_eq!(returned.object_view(dashed).zone, Zone::Hand);
    act(&mut returned, target(enemy));
    settle(&mut returned);
    assert_eq!(returned.object_view(enemy).damage, 1);

    let sweeper = put(&mut g, P, "Planar Cleansing", Zone::Hand);
    cast(&mut g, sweeper, None);
    passes(&mut g);
    for id in [source, dashed, ally, enemy] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    for _ in 0..2 {
        order_triggers(&mut g);
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(Q),
            },
        );
    }
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 18);
}
