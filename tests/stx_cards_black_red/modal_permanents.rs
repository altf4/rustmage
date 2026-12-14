use super::*;

fn discard(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    choose(game, |a| {
        matches!(a,Action::Discard{card:chosen} if *chosen==card)
            || matches!(a,Action::ChooseAdditionalCost{object:chosen}|Action::ChooseEffectObject{object:chosen} if *chosen==object)
    });
}

fn resolve_paid(game: &mut Game) {
    choose(game, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(game);
}

#[test]
fn a_journey_can_bring_its_front_face_back_and_its_oracle_uses_one_mana_for_a_revealed_spell() {
    let p = Player::P0;
    let mut g = scenario(p);
    for _ in 0..7 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let land = put(&mut g, p, "Mountain", Zone::Hand);
    let fee = put(&mut g, p, "Bear Cub", Zone::Hand);
    let jadzi = spawn(&mut g, p, identity(8849), Zone::Hand);
    back(&mut g, jadzi, &[]);
    pass_pair(&mut g);
    let mut below = g.clone();
    act(&mut below, Action::FinishLandSelection);
    settle(&mut below);
    assert_eq!(below.object_view(jadzi).zone, Zone::Graveyard);
    let object = g.object_ref(land);
    act(&mut g, Action::SelectLand { object });
    if g.legal_actions().contains(&Action::FinishLandSelection) {
        act(&mut g, Action::FinishLandSelection);
    }
    assert!(g.on_battlefield(land));
    assert!(!g.object_view(land).tapped);
    assert!(!g.observe(p.other()).objects.iter().any(|v| v.id == fee));
    branch_choice(&mut g, Action::Discard { card: fee });
    settle(&mut g);
    assert_eq!(g.object_view(jadzi).zone, Zone::Hand);
    cast(&mut g, jadzi, None);
    settle(&mut g);
    let top = put(&mut g, p, "Hill Giant", Zone::Library);
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(p.other())));
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    for viewer in [p, p.other()] {
        let seen = g.observe(viewer).last_library_reveal.unwrap().revealed;
        assert_eq!(seen.card, g.object_view(top).card);
        assert_eq!(
            seen.object,
            if viewer == p {
                g.object_ref(top)
            } else {
                RevealedLibraryCard::FACE_ONLY
            }
        );
    }
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    assert_eq!(decline.top_library_card(p), Some(top));
    let cast_revealed = Action::CastRevealedDuringResolution {
        object: g.object_ref(top),
        face: CastFace::Normal,
    };
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    branch_choice(&mut g, cast_revealed);
    pay(&mut g);
    let paid = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (paid.origin, paid.payment),
        (Zone::Library, [0, 0, 0, 0, 0, 1])
    );
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    settle(&mut g);
    assert!(g.on_battlefield(top));
    let extra = put(&mut g, p, "Island", Zone::Library);
    let again = put(&mut g, p, "Shock", Zone::Hand);
    g.state.players[p.index()].mana = [8; 6];
    cast(&mut g, again, Some(Target::Player(p.other())));
    settle(&mut g);
    assert!(g.on_battlefield(extra));
    let discarded = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, activation(jadzi, 0));
    discard(&mut g, discarded);
    pay_activation(&mut g);
    assert_eq!(g.object_view(discarded).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.object_view(jadzi).zone, Zone::Hand);
}

#[test]
fn the_two_celebrant_faces_watch_a_graveyard_activation_and_restrict_only_opposing_casts_and_loyalty()
 {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(q);
    let listener = spawn(&mut g, p, identity(8847), Zone::Battlefield);
    let grave = spawn(&mut g, q, identity(8803), Zone::Graveyard);
    let land = put(&mut g, q, "Mountain", Zone::Battlefield);
    act(&mut g, Action::TapMana { card: land });
    assert!(g.state.stack.is_empty());
    act(&mut g, activation(grave, 0));
    pay(&mut g);
    let triggered = g.state.stack.last().unwrap();
    assert_eq!(triggered.source.unwrap().id, listener);
    assert_eq!(triggered.event_player, Some(q));
    settle(&mut g);
    assert_eq!(g.state.players[q.index()].life, 19);
    let walker = put(&mut g, q, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let their_spell = put(&mut g, q, "Shock", Zone::Hand);
    assert!(g.legal_actions().contains(&activation(walker, 0)));
    act(&mut g, Action::Pass);
    act(&mut g, activation(listener, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, listener), (4, 1));
    assert_eq!(g.state.players[q.index()].life, 19);
    act(&mut g, Action::Pass);
    let silence = spawn(&mut g, p, identity(8847), Zone::Hand);
    back(&mut g, silence, &[]);
    settle(&mut g);
    assert_eq!(g.object_view(silence).zone, Zone::Exile);
    assert!(g.observe(q).casting_prohibited);
    assert!(!g.observe(p).casting_prohibited);
    reject(&mut g, Action::AnnounceCast { card: their_spell });
    reject(&mut g, activation(walker, 0));
    let ordinary = spawn(&mut g, q, identity(8803), Zone::Graveyard);
    assert!(g.legal_actions().contains(&activation(ordinary, 0)));
    act(&mut g, Action::Pass);
    let friendly_spell = put(&mut g, p, "Shock", Zone::Hand);
    assert!(g.legal_actions().contains(&Action::AnnounceCast {
        card: friendly_spell
    }));
}

#[test]
fn a_nontargeting_vanity_can_spare_a_hexproof_enemy_while_glyphweaver_saves_only_existing_allies() {
    let p = Player::P1;
    let mut g = scenario(p);
    let protector = spawn(&mut g, p, identity(8861), Zone::Battlefield);
    let protected = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let spare = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.objects[spare as usize].gained_keywords = Keywords::HEXPROOF;
    let enemy_walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(enemy_walker, CounterKind::Loyalty, 3);
    let earth = put(&mut g, p.other(), "Forest", Zone::Battlefield);
    let late = put(&mut g, p, "Bear Cub", Zone::Hand);
    let vanity = spawn(&mut g, p, identity(8861), Zone::Hand);
    back(&mut g, vanity, &[]);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    act(&mut g, activation(protector, 0));
    pay_activation(&mut g);
    assert_eq!(g.object_view(protector).zone, Zone::Exile);
    until(&mut g, |g| {
        g.object_view(protected)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    });
    g.move_object(late, Zone::Battlefield);
    assert!(
        !g.object_view(late)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    until(&mut g, |g| {
        matches!(g.state.pending, Pending::EffectChoice { .. })
    });
    let wrong = choose_object(&g, earth);
    reject(&mut g, wrong);
    let right = choose_object(&g, spare);
    branch_choice(&mut g, right);
    settle(&mut g);
    assert!(g.on_battlefield(spare) && g.on_battlefield(protected) && g.on_battlefield(earth));
    assert_eq!(g.object_view(enemy_walker).zone, Zone::Graveyard);
    assert_eq!(g.object_view(late).zone, Zone::Graveyard);
}

#[test]
fn an_activated_death_replacement_can_fund_a_pest_that_triggers_the_other_dean_on_its_death() {
    let p = Player::P0;
    let mut g = scenario(p);
    let valentin = spawn(&mut g, p, identity(8869), Zone::Battlefield);
    assert!(
        g.object_view(valentin)
            .keywords
            .contains(Keywords::MENACE.union(Keywords::LIFELINK))
    );
    let lisette = spawn(&mut g, p, identity(8869), Zone::Hand);
    back(&mut g, lisette, &[]);
    settle(&mut g);
    let victim = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(victim)));
    until(&mut g, |g| {
        g.legal_actions().contains(&Action::DeclineResolutionMana)
    });
    assert_eq!(g.object_view(victim).zone, Zone::Exile);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert!(active_tokens(&decline, p, identity(8985)).is_empty());
    resolve_paid(&mut g);
    let pest = active_tokens(&g, p, identity(8985))[0];
    let removal = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, removal, Some(Target::Card(pest)));
    until(&mut g, |g| {
        g.legal_actions().contains(&Action::DeclineResolutionMana)
    });
    assert_eq!(g.state.players[p.index()].life, 21);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.counter_count(valentin, CounterKind::PlusOne), 0);
    resolve_paid(&mut g);
    for card in [valentin, lisette] {
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 1);
        assert!(g.object_view(card).keywords.contains(Keywords::TRAMPLE));
    }
    let late = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    assert!(!g.object_view(late).keywords.contains(Keywords::TRAMPLE));
}

#[test]
fn a_dean_uses_entry_control_then_the_other_dean_counts_predeath_counters_and_deals_its_own_damage()
{
    let p = Player::P1;
    let mut g = scenario(p);
    let shaile = spawn(&mut g, p, identity(8863), Zone::Battlefield);
    assert!(
        g.object_view(shaile)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let friendly = put(&mut g, p, "Bear Cub", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Goblin Piker", Zone::Hand);
    g.move_object(friendly, Zone::Battlefield);
    g.move_object(foreign, Zone::Battlefield);
    g.change_controller(g.object_ref(friendly), p.other());
    g.change_controller(g.object_ref(foreign), p);
    act(&mut g, activation(shaile, 0));
    pay_activation(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(friendly, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(foreign, CounterKind::PlusOne), 0);
    let embrose = spawn(&mut g, p, identity(8863), Zone::Hand);
    back(&mut g, embrose, &[]);
    settle(&mut g);
    g.state.objects[embrose as usize].summoning_sick = false;
    act(&mut g, activation(embrose, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(embrose),
        },
    );
    let mut hostile = g.clone();
    act(
        &mut hostile,
        Action::ChooseTarget {
            target: Target::Card(friendly),
        },
    );
    pay_activation(&mut hostile);
    settle(&mut hostile);
    assert_eq!(hostile.object_view(friendly).damage, 2);
    assert_eq!(hostile.state.players[p.index()].cards_drawn_this_turn, 0);
    branch_choice(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    pay_activation(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
}
