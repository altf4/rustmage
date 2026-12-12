use super::*;

pub(super) fn choose_target(g: &mut Game, target: Target) {
    act(g, Action::ChooseTarget { target });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}
pub(super) fn commit_cost(g: &mut Game, material: CardId) {
    for _ in 0..9 {
        if g.state.announcing.is_none() {
            return;
        }
        let actions = g.legal_actions();
        let object = g.object_ref(material);
        if actions.contains(&Action::ChooseAdditionalCost { object }) {
            act(g, Action::ChooseAdditionalCost { object });
        } else if actions.contains(&Action::BeginOrderedCosts) {
            act(g, Action::BeginOrderedCosts);
        } else if let Some(action) = actions
            .iter()
            .find(|a| matches!(a, Action::ChooseCastCost { .. }))
        {
            act(g, action.clone());
        } else {
            pay(g);
        }
    }
    panic!("unfinished payment {:?}", g.state.pending);
}
#[test]
fn paid_activations_consume_their_own_resources() {
    for name in [
        "Dockside Chef",
        "Scrapyard Steelbreaker",
        "Inkrise Infiltrator",
        "Reckoner's Bargain",
    ] {
        let p = Player::P0;
        let mut g = scenario(p);
        let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Battlefield);
        let sorcery = name == "Reckoner's Bargain";
        let source = put(
            &mut g,
            p,
            name,
            if sorcery {
                Zone::Hand
            } else {
                Zone::Battlefield
            },
        );
        let initial = stats(&g, source);
        if sorcery {
            act(&mut g, Action::AnnounceCast { card: source });
        } else {
            act(&mut g, activate(source, 0));
        }
        commit_cost(&mut g, artifact);
        settle(&mut g);
        if name != "Inkrise Infiltrator" {
            assert_eq!(g.object_view(artifact).zone, Zone::Graveyard);
        }
        match name {
            "Dockside Chef" => assert_eq!(g.hand_count(p), 1),
            "Scrapyard Steelbreaker" => {
                assert_eq!(stats(&g, source), (initial.0 + 2, initial.1 + 1))
            }
            "Inkrise Infiltrator" => {
                assert!(g.keywords(source).contains(Keywords::FLYING));
                assert_eq!(stats(&g, source), (3, 4));
            }
            _ => {
                assert_eq!(g.hand_count(p), 2);
                assert_eq!(g.state.players[p.index()].life, 22);
            }
        }
    }
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Undercity Scrounger", Zone::Battlefield);
    reject(&mut g, activate(source, 0));
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.move_object(victim, Zone::Graveyard);
    act(&mut g, activate(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(source).tapped);
    assert!(
        g.state
            .objects
            .iter()
            .enumerate()
            .any(|(i, o)| o.zone == Zone::Battlefield
                && o.controller == p
                && g.has_subtype(i as CardId, "Treasure"))
    );
}
#[test]
fn channel_abilities_pay_from_hand_and_the_creatures_keep_their_battlefield_abilities() {
    for name in ["Ironhoof Boar", "Reinforced Ronin", "Twinshot Sniper"] {
        let p = Player::P1;
        let mut g = scenario(p);
        let host = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let source = put(&mut g, p, name, Zone::Hand);
        let mut body = g.clone();
        cast(&mut body, source, None);
        if name == "Twinshot Sniper" {
            pair(&mut body);
            choose_target(&mut body, Target::Player(p.other()));
        }
        settle(&mut body);
        if name == "Twinshot Sniper" {
            assert_eq!(body.state.players[p.other().index()].life, 18);
            assert!(body.keywords(source).contains(Keywords::REACH));
        } else {
            assert!(body.keywords(source).contains(Keywords::HASTE));
        }
        if name == "Reinforced Ronin" {
            body.begin_step(Step::End);
            body.prepare_triggers();
            settle(&mut body);
            assert_eq!(body.object_view(source).zone, Zone::Hand);
        } else if name == "Ironhoof Boar" {
            assert!(body.keywords(source).contains(Keywords::TRAMPLE));
        }
        g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
        act(&mut g, activate(source, 0));
        if name == "Ironhoof Boar" {
            choose_target(&mut g, Target::Card(host));
        }
        if name == "Twinshot Sniper" {
            choose_target(&mut g, Target::Player(p.other()));
        }
        pay(&mut g);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        settle(&mut g);
        match name {
            "Ironhoof Boar" => {
                assert_eq!(stats(&g, host), (5, 3));
                assert!(g.keywords(host).contains(Keywords::TRAMPLE));
            }
            "Reinforced Ronin" => assert_eq!(g.hand_count(p), 1),
            _ => assert_eq!(g.state.players[p.other().index()].life, 18),
        }
    }
}
#[test]
fn targeted_spells_damage_destroy_and_reward_the_caster() {
    let p = Player::P0;
    for modified in [false, true] {
        let mut g = scenario(p);
        let ours = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        if modified {
            g.add_counter(ours, CounterKind::Charge, 1);
        }
        let a = put(&mut g, p, "Ambitious Assault", Zone::Hand);
        cast(&mut g, a, None);
        settle(&mut g);
        assert_eq!(stats(&g, ours), (4, 2));
        assert_eq!(g.hand_count(p), u32::from(modified) as usize);
        let flare = put(&mut g, p, "Kami's Flare", Zone::Hand);
        cast(&mut g, flare, Some(Target::Card(theirs)));
        settle(&mut g);
        assert_eq!(g.object_view(theirs).zone, Zone::Graveyard);
        assert_eq!(
            g.state.players[p.other().index()].life,
            if modified { 18 } else { 20 }
        );
    }
    let mut g = scenario(p);
    let ours = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let opp = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let wave = put(&mut g, p, "Seismic Wave", Zone::Hand);
    announce(
        &mut g,
        wave,
        &[Target::Player(p.other()), Target::Player(p.other())],
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 18);
    assert_eq!(g.object_view(opp).damage, 1);
    assert_eq!(g.object_view(ours).damage, 0);
    let dead = put(&mut g, p, "You Are Already Dead", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: dead });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ours),
        },
    );
    choose_target(&mut g, Target::Card(opp));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(opp).zone, Zone::Graveyard);
    assert_eq!(g.hand_count(p), 1);
    let wipe = put(&mut g, p, "Malicious Malfunction", Zone::Hand);
    cast(&mut g, wipe, None);
    settle(&mut g);
    assert_eq!(g.object_view(ours).zone, Zone::Exile);
    let song = put(&mut g, p, "Towashi Songshaper", Zone::Battlefield);
    let fresh = put(&mut g, p, "Swiftfoot Boots", Zone::Hand);
    cast(&mut g, fresh, None);
    settle(&mut g);
    assert_eq!(stats(&g, song), (3, 2));
    let wall = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let ogre = put(&mut g, p, "Unstoppable Ogre", Zone::Hand);
    cast(&mut g, ogre, None);
    pair(&mut g);
    place_simultaneous_triggers(&mut g, Some(Target::Card(wall)));
    settle(&mut g);
    g.begin_step(Step::BeginCombat);
    pair(&mut g);
    act(&mut g, Action::Attack { card: song });
    act(&mut g, Action::FinishAttackers);
    pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: wall,
            attacker: song,
        },
    );
}
#[test]
fn revealed_hand_or_vehicle_counters() {
    let p = Player::P1;
    let mut g = scenario(p);
    let car = put(&mut g, p, "Hoard Hauler", Zone::Battlefield);
    let nonland = put(&mut g, p.other(), "Shock", Zone::Hand);
    let source = put(&mut g, p, "Reckoner Shakedown", Zone::Hand);
    cast(&mut g, source, Some(Target::Player(p.other())));
    pair(&mut g);
    let mut take = g.clone();
    let selected = take.object_ref(nonland);
    act(
        &mut take,
        Action::ChooseHandCard {
            object: Some(selected),
        },
    );
    settle(&mut take);
    assert_eq!(take.object_view(nonland).zone, Zone::Graveyard);
    assert_eq!(take.counter_count(car, CounterKind::PlusOne), 0);
    act(&mut g, Action::ChooseHandCard { object: None });
    let object = g.object_ref(car);
    act(&mut g, Action::ChooseEffectObject { object });
    settle(&mut g);
    assert_eq!(g.counter_count(car, CounterKind::PlusOne), 2);
    assert_eq!(g.object_view(nonland).zone, Zone::Hand);
}
#[test]
fn invoke_calamity_casts_from_both_zones() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Quick Study", Zone::Hand);
    let second = put(&mut g, p, "Cancel", Zone::Graveyard);
    let source = put(&mut g, p, "Invoke Calamity", Zone::Hand);
    cast(&mut g, source, None);
    pair(&mut g);
    let object = g.object_ref(first);
    act(
        &mut g,
        Action::CastFreeDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    let object = g.object_ref(second);
    act(
        &mut g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    choose_target(&mut g, Target::Spell(first));
    if g.state.announcing.is_some() {
        pay(&mut g);
    }
    act(&mut g, Action::FinishResolutionCasts);
    settle(&mut g);
    for id in [first, second, source] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.hand_count(p), 0);
}
#[test]
fn a_single_qualifying_attack_generates_each_printed_reward() {
    let p = Player::P0;
    for name in [
        "Akki Ronin",
        "Peerless Samurai",
        "Heiko Yamazaki, the General",
        "Tempered in Solitude",
    ] {
        let mut g = scenario(p);
        put(&mut g, p, name, Zone::Battlefield);
        let warrior = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
        let discard = put(&mut g, p, "Mountain", Zone::Hand);
        let artifact = put(&mut g, p, "Swiftfoot Boots", Zone::Graveyard);
        let top = put(&mut g, p, "Mountain", Zone::Library);
        g.begin_step(Step::BeginCombat);
        pair(&mut g);
        act(&mut g, Action::Attack { card: warrior });
        act(&mut g, Action::FinishAttackers);
        if name.starts_with("Heiko") {
            choose_target(&mut g, Target::Card(artifact));
        }
        assert!(!g.state.stack.is_empty(), "{name}");
        pair(&mut g);
        if name == "Akki Ronin" {
            act(&mut g, Action::Discard { card: discard });
            if g.legal_actions().contains(&Action::DeclineEffectPayment) {
                act(&mut g, Action::DeclineEffectPayment);
            }
            settle(&mut g);
            assert_eq!(g.object_view(top).zone, Zone::Hand);
        } else if name == "Peerless Samurai" {
            assert_eq!(
                g.observe(p).players[p.index()]
                    .turn_cast_grants
                    .unwrap()
                    .next_spell_generic_reduction,
                1
            );
        } else if name == "Tempered in Solitude" {
            assert_eq!(g.object_view(top).zone, Zone::Exile);
        } else {
            g.begin_step(Step::Main2);
            g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
            assert!(
                g.legal_actions()
                    .iter()
                    .any(|a| matches!(a,Action::AnnounceCast{card} if *card==artifact))
            );
        }
    }
}
#[test]
fn shrine_payment_creates_a_new_trigger_and_counts_living_shrines() {
    let p = Player::P1;
    for name in ["Go-Shintai of Hidden Cruelty", "Go-Shintai of Ancient Wars"] {
        let mut g = scenario(p);
        let shrine = put(&mut g, p, name, Zone::Battlefield);
        let other = put(&mut g, p, "Southern Air Temple", Zone::Battlefield);
        let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        g.begin_step(Step::End);
        g.prepare_triggers();
        pair(&mut g);
        choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        if name.ends_with("Cruelty") {
            choose_target(&mut g, Target::Card(bear));
        } else {
            choose_target(&mut g, Target::Player(p.other()));
        }
        let mut changed = g.clone();
        changed.move_object(other, Zone::Graveyard);
        settle(&mut changed);
        settle(&mut g);
        if name.ends_with("Cruelty") {
            assert!(g.keywords(shrine).contains(Keywords::DEATHTOUCH));
            assert!(changed.on_battlefield(bear));
            assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
        } else {
            assert!(g.keywords(shrine).contains(Keywords::FIRST_STRIKE));
            assert_eq!(g.state.players[p.other().index()].life, 18);
            assert_eq!(changed.state.players[p.other().index()].life, 19);
        }
    }
}
