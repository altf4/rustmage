use super::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
fn resolve_to_choice(g: &mut Game, p: Player, spell: Card) {
    let s = spawn(g, p, spell, Zone::Hand);
    if g.actor() != Some(p) {
        act(g, Action::Pass);
    }
    cast(g, s, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}

#[test]
fn by_invitation_only_sacrifices_the_chosen_number() {
    for active in [Player::P0, Player::P1] {
        let caster = active;
        let mut g = scenario(active);
        let [a, b, c] = [active, active, active.other()]
            .map(|p| spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield));
        let lock = g.object_ref(b);
        g.grant_keyword_effects(&[b], lock, Keywords::CANT_BE_SACRIFICED);
        resolve_to_choice(
            &mut g,
            caster,
            Card::from_name("By Invitation Only").unwrap(),
        );
        assert_eq!(
            g.legal_actions(),
            std::iter::once(Action::Concede)
                .chain((0..=13).map(|value| Action::ChooseSacrificeNumber { value }))
                .collect::<Vec<_>>()
        );
        reject(&mut g, Action::ChooseSacrificeNumber { value: 14 });
        let saved = g.snapshot();
        let mut zero = g.clone();
        act(&mut zero, Action::ChooseSacrificeNumber { value: 0 });
        settle(&mut zero);
        assert!([a, b, c].into_iter().all(|id| zero.on_battlefield(id)));
        let high = Action::ChooseSacrificeNumber { value: 13 };
        let index = g.legal_actions().iter().position(|x| x == &high).unwrap();
        let mut branch = g.clone();
        branch.restore(&saved).unwrap();
        branch
            .apply_index(caster, branch.revision(), index)
            .unwrap();
        act(&mut g, high);
        assert_eq!(g.snapshot(), branch.snapshot());
        assert_eq!(g.actor(), Some(active));
        reject(&mut g, Action::Sacrifice { object: lock });
        let chosen = g.object_ref(a);
        act(&mut g, Action::Sacrifice { object: chosen });
        assert_eq!(g.actor(), Some(active.other()));
        for viewer in [active, active.other()] {
            let v = g.observe(viewer).effect_choice.unwrap();
            assert_eq!(v.selected[active.index()], [chosen]);
            assert_eq!(v.required, [1, 1]);
        }
        assert!(g.on_battlefield(a));
        let other = g.object_ref(c);
        act(&mut g, Action::Sacrifice { object: other });
        settle(&mut g);
        assert!(g.on_battlefield(b));
        assert_eq!(g.object_view(a).zone, Zone::Graveyard);
        assert_eq!(g.object_view(c).zone, Zone::Graveyard);
    }
}

#[test]
fn consuming_tide_retains_one_nonland_and_compares_hands() {
    let p = Player::P1;
    for extra in [false, true] {
        let mut g = scenario(p);
        let kept = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
        let kept_other = spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
        let owned = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
        g.record_control(g.object_ref(owned), p, None);
        let land = spawn(&mut g, p, Card::Forest, Zone::Battlefield);
        if !extra {
            spawn(&mut g, p, Card::Forest, Zone::Hand);
        }
        resolve_to_choice(&mut g, p, Card::from_name("Consuming Tide").unwrap());
        let choice = |object| Action::ChooseEffectObject { object };
        let l = g.object_ref(land);
        let k = g.object_ref(kept);
        let o = g.object_ref(kept_other);
        reject(&mut g, choice(l));
        reject(&mut g, choice(o));
        reject(&mut g, Action::FinishEffectChoice);
        act(&mut g, choice(k));
        assert_eq!(
            g.observe(p.other()).effect_choice.unwrap().selected[p.index()],
            [k]
        );
        assert!(g.on_battlefield(owned));
        act(&mut g, choice(o));
        settle(&mut g);
        assert_eq!(g.object_view(owned).zone, Zone::Hand);
        assert_eq!(g.object_view(owned).owner, p.other());
        assert!(
            [kept, kept_other, land]
                .into_iter()
                .all(|id| g.on_battlefield(id))
        );
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            u64::from(extra)
        );
    }
}

#[test]
fn sigardas_summons_updates_base_flying_and_angel_subtype() {
    let enchant = Card::from_name("Sigarda's Summons").unwrap();
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let rival = spawn(&mut g, p.other(), Card::GoblinPiker, Zone::Battlefield);
    let provider = spawn(&mut g, p, enchant, Zone::Battlefield);
    let check = |g: &Game, id, base, angel| {
        assert_eq!(stats(g, id), base);
        assert_eq!(g.has_subtype(id, "Angel"), angel);
        assert_eq!(g.keywords(id).contains(Keywords::FLYING), angel);
    };
    check(&g, bear, (2, 2), false);
    g.add_counter(bear, CounterKind::PlusOne, 1);
    g.add_counter(rival, CounterKind::PlusOne, 2);
    check(&g, bear, (5, 5), true);
    check(&g, rival, (4, 3), false);
    assert!(g.has_subtype(bear, "Bear"));
    g.record_control(g.object_ref(provider), p.other(), None);
    check(&g, bear, (3, 3), false);
    check(&g, rival, (6, 6), true);
    g.remove_all_counters(rival);
    check(&g, rival, (2, 1), false);
}

#[test]
fn thalia_taxes_both_players_noncreature_spells() {
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let own = spawn(
            &mut g,
            p,
            Card::from_name("Thalia, Guardian of Thraben").unwrap(),
            Zone::Battlefield,
        );
        assert!(g.object_view(own).keywords.contains(Keywords::FIRST_STRIKE));
        let other = spawn(
            &mut g,
            p.other(),
            Card::from_name("Thalia, Guardian of Thraben").unwrap(),
            Zone::Battlefield,
        );
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        let creature = spawn(&mut g, p, Card::GrizzlyBears, Zone::Hand);
        assert_eq!(g.spell_generic_tax(p, creature, Card::GrizzlyBears), 0);
        g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 3];
        reject(&mut g, Action::AnnounceCast { card: spell });
        g.move_object(other, Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(
            &mut g,
            Action::PayCosts {
                payment: [0, 1, 0, 0, 0, 2],
            },
        );
        act(
            &mut g,
            Action::PayCosts {
                payment: [0, 1, 0, 0, 0, 3],
            },
        );
        settle(&mut g);
        assert_eq!(g.object_view(own).zone, Zone::Battlefield);
    }
}

#[test]
fn geralf_grants_other_zombies_flying_and_uses_sacrificed_toughness() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Geralf, Visionary Stitcher", Zone::Battlefield);
    let zombie = put(&mut g, p, "Diregraf Ghoul", Zone::Battlefield);
    assert!(g.object_view(zombie).keywords.contains(Keywords::FLYING));
    let victim = put(&mut g, p, "Goblin Piker", Zone::Battlefield);
    g.add_counter(victim, CounterKind::PlusOne, 3);
    let old = g.object_ref(victim);
    let own = g.object_ref(source);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut g, Action::ChooseAdditionalCost { object: own });
    act(&mut g, Action::ChooseAdditionalCost { object: old });
    pay(&mut g);
    assert_eq!(
        g.state
            .stack
            .last()
            .unwrap()
            .sacrificed_toughness
            .as_deref(),
        Some(&4)
    );
    let mut signed = g.clone();
    // A signed frozen value can survive a copied ability or mana-payment subaction
    // even though a negative-toughness creature cannot survive priority.
    signed.state.stack.last_mut().unwrap().sacrificed_toughness = Some(Box::new(-1));
    for _ in 0..2 {
        put(&mut signed, p, "Death Baron", Zone::Battlefield);
    }
    signed.move_object(source, Zone::Hand);
    let snapshot = signed.snapshot();
    signed.restore(&snapshot).unwrap();
    settle(&mut signed);
    let saved = signed
        .state
        .objects
        .iter()
        .position(|object| object.is_token() && object.zone == Zone::Battlefield)
        .unwrap() as CardId;
    assert_eq!(stats(&signed, saved), (1, 1));
    g.move_object(source, Zone::Hand);
    settle(&mut g);
    let token = g
        .state
        .objects
        .iter()
        .position(|object| object.is_token() && object.zone == Zone::Battlefield)
        .unwrap() as CardId;
    assert_eq!(stats(&g, token), (4, 4));
    assert!(g.has_subtype(token, "Zombie"));
    assert_eq!(g.object_view(token).colors, 2);
    assert!(!g.object_view(zombie).keywords.contains(Keywords::FLYING));
}
