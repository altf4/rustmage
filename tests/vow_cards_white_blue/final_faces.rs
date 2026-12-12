use super::*;
fn finish(g: &mut Game, pick: impl Fn(&Action) -> bool) {
    for _ in 0..64 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. }) || pick(a)
        });
    }
    panic!("resolution budget");
}
fn end(g: &mut Game) {
    g.begin_step(Step::End);
    g.give_priority();
    g.prepare_triggers();
    finish(g, |_| false);
}
#[test]
fn panicked_bystander_and_cackling_culprit_gain_life_for_each_death() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bystander = put(&mut g, p, "Panicked Bystander", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.move_object(foe, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 20);
    for _ in 0..2 {
        let c = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        g.move_object(c, Zone::Graveyard);
        g.prepare_triggers();
        settle(&mut g);
    }
    assert_eq!(g.state.players[p.index()].life, 22);
    let mut short = g.clone();
    end(&mut short);
    assert_eq!(short.object_view(bystander).name, "Panicked Bystander");
    let c = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.move_object(c, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    end(&mut g);
    assert_eq!(g.object_view(bystander).name, "Cackling Culprit");
    g.state.players[p.index()].mana = [0, 0, 1, 0, 0, 1];
    act(&mut g, activate(bystander, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.object_view(bystander)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    g.move_object(bystander, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 24);
}
#[test]
fn wedding_announcement_counts_attackers_and_transforms_after_three_invitations() {
    let p = Player::P1;
    let mut base = scenario(p);
    let wedding = put(&mut base, p, "Wedding Announcement", Zone::Battlefield);
    let [a, b] = [0, 1].map(|_| put(&mut base, p, "Bear Cub", Zone::Battlefield));
    let enemy = put(&mut base, p.other(), "Hill Giant", Zone::Battlefield);
    for (attack, draws) in [(false, 0), (true, 1)] {
        let mut g = base.clone();
        g.add_counter(wedding, CounterKind::Invitation, 2);
        if attack {
            begin_attack(&mut g, &[a, b]);
            g.move_object(b, Zone::Hand);
        }
        end(&mut g);
        assert_eq!(g.object_view(wedding).name, "Wedding Festivity");
        assert_eq!(g.counter_count(wedding, CounterKind::Invitation), 3);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draws);
        assert_eq!(stats(&g, a), (3, 3));
        assert_eq!(stats(&g, enemy), (3, 3));
        let tokens = g
            .state
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.is_token())
            .count();
        assert_eq!(tokens, usize::from(!attack));
    }
}
#[test]
fn soulcipher_board_mills_a_chosen_card_then_transforms_as_its_omens_run_out() {
    let p = Player::P0;
    let mut g = scenario(p);
    let board = put(&mut g, p, "Soulcipher Board", Zone::Hand);
    cast(&mut g, board, None);
    settle(&mut g);
    assert_eq!(g.counter_count(board, CounterKind::Omen), 3);
    let a = put(&mut g, p, "Hill Giant", Zone::Library);
    let b = put(&mut g, p, "Forest", Zone::Library);
    act(&mut g, activate(board, 0));
    pay(&mut g);
    finish(&mut g, |act| {
        matches!(act,Action::SelectLibrary{card} if *card==a)
            || matches!(act, Action::FinishLibrarySelection)
    });
    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    assert_eq!(g.top_library_card(p), Some(b));
    assert_eq!(g.counter_count(board, CounterKind::Omen), 2);
    let x = put(&mut g, p, "Bear Cub", Zone::Hand);
    let y = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let moves = g.move_objects_raw(&[x, y], Zone::Graveyard);
    g.finish_zone_events(&moves, &[]);
    g.prepare_triggers();
    finish(&mut g, |_| false);
    assert_eq!(g.object_view(board).name, "Cipherbound Spirit");
    assert!(g.object_view(board).keywords.contains(Keywords::FLYING));
    let rival = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let flyer = put(&mut g, p.other(), "Welcoming Vampire", Zone::Battlefield);
    g.state.objects[board as usize].tapped = false;
    let mut block = g.clone();
    block.state.active = p.other();
    begin_attack(&mut block, &[rival, flyer]);
    assert!(!block.can_block_pair(board, rival));
    assert!(block.can_block_pair(board, flyer));
    let discard = put(&mut g, p, "Forest", Zone::Hand);
    act(&mut g, activate(board, 0));
    pay(&mut g);
    finish(
        &mut g,
        |a| matches!(a,Action::Discard{card}if *card==discard),
    );
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn both_bystander_faces_see_themselves_die_as_noncreature_treasures() {
    let p = Player::P1;
    for transformed in [false, true] {
        let mut g = scenario(p);
        put(&mut g, p, "Vraska, the Silencer", Zone::Battlefield);
        let source = put(&mut g, p.other(), "Panicked Bystander", Zone::Battlefield);
        let kill = put(&mut g, p, "Murder", Zone::Hand);
        cast(&mut g, kill, Some(Target::Card(source)));
        finish(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
        let treasure = g.object_view(source);
        assert_eq!((treasure.kinds, treasure.controller), (16, p));
        assert_eq!(g.state.players[p.other().index()].life, 21);
        if transformed {
            g.transform_permanents(&[treasure.reference]);
            assert_eq!(g.object_view(source).name, "Cackling Culprit");
        }
        g.state.objects[source as usize].tapped = false;
        act(
            &mut g,
            Action::TapGrantedMana {
                card: source,
                grantor: treasure.reference,
                production: [1, 0, 0, 0, 0, 0],
            },
        );
        if matches!(g.state.pending, Pending::EffectMana { .. }) {
            act(
                &mut g,
                Action::ChooseMana {
                    production: [1, 0, 0, 0, 0, 0],
                },
            );
        }
        g.prepare_triggers();
        finish(&mut g, |_| false);
        assert_eq!(g.object_view(source).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].life, 21);
    }
}
