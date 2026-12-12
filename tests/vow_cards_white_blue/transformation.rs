use super::*;
#[test]
fn radiant_grace_returns_as_a_curse_and_taps_its_players_creatures() {
    let front = Card::from_name("Radiant Grace").unwrap();
    let back = Card::from_name("Radiant Restraints").unwrap();
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let aura = spawn(&mut g, p, front, Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bear)));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (3, 2));
    assert!(g.object_view(bear).keywords.contains(Keywords::VIGILANCE));
    g.record_control(g.object_ref(aura), p.other(), None);
    g.move_object(bear, Zone::Graveyard);
    g.state_based_actions();
    g.prepare_triggers();
    let target = Action::ChooseTarget {
        target: Target::Player(p),
    };
    assert!(g.legal_actions().contains(&target));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(&mut g, target);
    let mut stale = g.clone();
    stale.move_object(aura, Zone::Hand);
    stale.move_object(aura, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(aura).zone, Zone::Graveyard);
    settle(&mut g);
    let curse = g.object_view(aura);
    assert_eq!(
        (
            curse.card,
            curse.owner,
            curse.controller,
            curse.attached_to_player
        ),
        (back, p, p.other(), Some(p))
    );
    assert_eq!(stats(&g, bear), (3, 2));
    assert!(g.object_view(bear).keywords.contains(Keywords::VIGILANCE));
    g.record_control(g.object_ref(aura), p, None);
    for owner in [p, p.other()] {
        let id = spawn(&mut g, owner, Card::GoblinPiker, Zone::Hand);
        g.move_object(id, Zone::Battlefield);
        assert_eq!(g.object_view(id).tapped, owner == p);
    }
}

fn free(card: CardId, source: ObjectRef) -> Action {
    Action::AnnounceLinkedFree {
        card,
        source,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn jacob_hauken_and_haukens_insight_share_hidden_cards_and_one_play() {
    let p = Player::P0;
    let front = Card::from_name("Jacob Hauken, Inspector").unwrap();
    let back = Card::from_name("Hauken's Insight").unwrap();
    let mut g = scenario(p);
    let id = spawn(&mut g, p, front, Zone::Battlefield);
    let source = g.object_ref(id);
    let card = spawn(&mut g, p, Card::Divination, Zone::Library);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: id,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(&mut g);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert!(g.observe(p.other()).effect_choice.is_none());
    let object = g.object_ref(card);
    act(&mut g, Action::SelectResolutionExile { object });
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(decline.can_view_hideaway(p, decline.object_ref(card)));
    reject(&mut decline, free(card, source));
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(g.state.objects[id as usize].card, back);
    g.state.turn += 1;
    let land = g.top_library_card(p).unwrap();
    let view = g.object_view(id);
    assert!(g.queue_trigger(&view, 0));
    g.prepare_triggers();
    settle(&mut g);
    let play = Action::PlayLinkedFreeLand {
        source,
        object: g.object_ref(land),
        face: CastFace::Normal,
    };
    let spell = free(card, source);
    assert_eq!(g.observe(p).linked_exile.len(), 2);
    assert!(g.observe(p.other()).linked_exile.is_empty());
    g.state.step = Step::Upkeep;
    reject(&mut g, play.clone());
    reject(&mut g, spell.clone());
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana = [0; 6];
    let saved = g.snapshot();
    let mut land_branch = g.clone();
    let index = g.legal_actions().iter().position(|a| a == &play).unwrap();
    land_branch
        .apply_index(p, land_branch.revision(), index)
        .unwrap();
    act(&mut g, play.clone());
    assert_eq!(g.snapshot(), land_branch.snapshot());
    assert_eq!(g.object_view(land).zone, Zone::Battlefield);
    reject(&mut g, spell.clone());
    g.restore(&saved).unwrap();
    act(&mut g, spell);
    pay(&mut g);
    settle(&mut g);
    reject(&mut g, play.clone());
    g.state.turn += 1;
    assert!(g.legal_actions().contains(&play));
    g.move_object(id, Zone::Hand);
    g.move_object(id, Zone::Battlefield);
    reject(&mut g, play);
    assert!(g.can_view_hideaway(p, g.object_ref(land)));
    assert!(!g.can_view_hideaway(p.other(), g.object_ref(land)));
}
