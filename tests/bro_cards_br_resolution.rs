use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn br_activate(g: &mut Game, id: CardId, ability: u16) {
    act(
        g,
        Action::AnnounceActivate {
            card: id,
            ability,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
}
fn select(game: &Game, card: CardId) -> Action {
    Action::ChooseHandCard {
        object: Some(game.object_ref(card)),
    }
}

#[test]
fn consecutive_mandatory_choices_leave_both_cards_in_place_until_the_exile_event() {
    for player in [Player::P0, Player::P1] {
        let victim = player.other();
        for hand_match in [true, false] {
            for grave_match in [true, false] {
                let mut game = scenario(player);
                let spell = put(&mut game, player, "Dreams of Steel and Oil", Zone::Hand);
                let decoy = put(&mut game, victim, "Mountain", Zone::Hand);
                let own = put(&mut game, player, "Short Bow", Zone::Graveyard);
                let hand = hand_match.then(|| put(&mut game, victim, "Short Bow", Zone::Hand));
                let grave =
                    grave_match.then(|| put(&mut game, victim, "Grizzly Bears", Zone::Graveyard));
                assert!(!game.observe(player).objects.iter().any(|v| v.id == decoy));
                cast(&mut game, spell, Some(Target::Player(victim)));
                act(&mut game, Action::Pass);
                act(&mut game, Action::Pass);
                assert!(
                    game.observe(player)
                        .known_hand
                        .contains(&game.object_ref(decoy))
                );
                if let Some(hand) = hand {
                    reject(&mut game, Action::ChooseHandCard { object: None });
                    let wrong = select(&game, decoy);
                    reject(&mut game, wrong);
                    let action = select(&game, hand);
                    let before = game.snapshot();
                    let index = game
                        .legal_actions()
                        .iter()
                        .position(|a| *a == action)
                        .unwrap();
                    let mut indexed = game.clone();
                    indexed.apply_index(player, game.revision(), index).unwrap();
                    act(&mut game, action);
                    assert_eq!(game.snapshot(), indexed.snapshot());
                    indexed.restore(&before).unwrap();
                    assert_eq!(indexed.snapshot(), before);
                }
                if let Some(grave) = grave {
                    if let Some(hand) = hand {
                        assert_eq!(game.object_view(hand).zone, Zone::Hand);
                        assert_eq!(
                            game.observe(victim).hand_choice.unwrap().selected,
                            [game.object_ref(hand)]
                        );
                    }
                    assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
                    reject(&mut game, Action::ChooseHandCard { object: None });
                    let wrong = select(&game, own);
                    reject(&mut game, wrong);
                    let action = select(&game, grave);
                    act(&mut game, action);
                }
                settle(&mut game);
                for id in hand.into_iter().chain(grave) {
                    assert_eq!(game.object_view(id).zone, Zone::Exile);
                }
                assert_eq!(game.object_view(own).zone, Zone::Graveyard);
                assert!(
                    game.observe(player)
                        .known_hand
                        .contains(&game.object_ref(decoy))
                );
                assert_eq!(
                    game.state.players[victim.index()].cards_discarded_this_turn,
                    0
                );
            }
        }
    }
}
fn start(player: Player, count: usize) -> (Game, Vec<CardId>) {
    let mut game = scenario(player);
    while let Some(id) = game.state.players[player.index()].library.last().copied() {
        game.move_object(id, Zone::Hand);
    }
    let cards: Vec<_> = [
        "Island",
        "Mountain",
        "Swamp",
        "Plains",
        "Grizzly Bears",
        "Short Bow",
        "Forest",
    ]
    .into_iter()
    .take(count)
    .rev()
    .map(|name| put(&mut game, player, name, Zone::Library))
    .collect::<Vec<_>>()
    .into_iter()
    .rev()
    .collect();
    let spell = put(&mut game, player, "Hostile Negotiations", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player));
    (game, cards)
}

fn apply_both(game: &mut Game, action: Action) {
    let before = game.snapshot();
    let revision = game.revision();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, revision, index).unwrap();
    act(game, action);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
}

#[test]
fn partial_and_empty_piles_can_be_revealed_and_given_away() {
    for player in [Player::P0, Player::P1] {
        for count in [0, 2, 4, 7] {
            let (game, cards) = start(player, count);
            let opp = player.other();
            let first = count.min(3);
            let end = count.min(6);
            let known = game
                .observe(player)
                .library_piles
                .unwrap()
                .concealed_piles
                .unwrap();
            assert_eq!(
                known[0].iter().map(|o| o.id).collect::<Vec<_>>(),
                cards[..first]
            );
            assert_eq!(
                known[1].iter().map(|o| o.id).collect::<Vec<_>>(),
                cards[first..end]
            );
            let observer = game.observe(opp);
            let view = observer.library_piles.unwrap();
            assert_eq!(view.concealed_pile_sizes, Some([first, end - first]));
            assert!(
                view.concealed_piles.is_none()
                    && view.face_down.is_none()
                    && view.face_up.is_empty()
            );
            for &id in &cards[..end] {
                assert_eq!(game.object_view(id).zone, Zone::Exile);
                assert!(!observer.objects.iter().any(|o| o.id == id));
            }
            for reveal_first in [true, false] {
                let mut revealed = game.clone();
                let (up, down) = if reveal_first {
                    (&cards[..first], &cards[first..end])
                } else {
                    (&cards[first..end], &cards[..first])
                };
                let pile = if reveal_first {
                    LibraryPile::First
                } else {
                    LibraryPile::Second
                };
                apply_both(&mut revealed, Action::ChooseLibraryPile { pile });
                assert_eq!(revealed.actor(), Some(opp));
                let observer = revealed.observe(opp);
                let view = observer.library_piles.unwrap();
                assert_eq!(view.face_up.iter().map(|o| o.id).collect::<Vec<_>>(), up);
                assert_eq!(view.face_down_count, down.len());
                assert!(view.face_down.is_none());
                assert!(
                    down.iter()
                        .all(|id| !observer.objects.iter().any(|o| o.id == *id))
                );
                for choose_up in [false, true] {
                    let mut result = revealed.clone();
                    let pile = if choose_up {
                        LibraryPile::FaceUp
                    } else {
                        LibraryPile::FaceDown
                    };
                    apply_both(&mut result, Action::ChooseLibraryPile { pile });
                    settle(&mut result);
                    assert_eq!(result.state.players[player.index()].life, 17);
                    let observer = result.observe(opp);
                    for &id in &cards[..end] {
                        let hand = up.contains(&id) == choose_up;
                        assert_eq!(
                            result.object_view(id).zone,
                            if hand { Zone::Hand } else { Zone::Graveyard }
                        );
                        if hand {
                            assert_eq!(
                                observer.known_hand.contains(&result.object_ref(id)),
                                choose_up
                            );
                        }
                    }
                    if count > end {
                        assert_eq!(result.object_view(cards[end]).zone, Zone::Library);
                    }
                }
            }
        }
    }
}
#[test]
fn each_qualifying_controller_gets_one_bear_and_the_enchantment_witnesses_it_before_destruction() {
    for mine in [false, true] {
        for theirs in [false, true] {
            let p = Player::P1;
            let mut g = scenario(p);
            let spell = put(&mut g, p, "Fade from History", Zone::Hand);
            let enchantment = mine.then(|| put(&mut g, p, "Impact Tremors", Zone::Battlefield));
            let duplicate = mine.then(|| put(&mut g, p, "Short Bow", Zone::Battlefield));
            let stolen = theirs.then(|| {
                let id = put(&mut g, p, "Short Bow", Zone::Battlefield);
                g.record_control(g.object_ref(id), p.other(), None);
                id
            });
            let phased = put(&mut g, p.other(), "Short Bow", Zone::Battlefield);
            g.phase_out_batch(&[phased]);
            cast(&mut g, spell, None);
            settle(&mut g);
            for id in enchantment.into_iter().chain(duplicate).chain(stolen) {
                assert_eq!(g.object_view(id).zone, Zone::Graveyard);
            }
            for (player, qualifies) in [(p, mine), (p.other(), theirs)] {
                let tokens: Vec<_> = g.controlled_token_ids(player).collect();
                assert_eq!(tokens.len(), usize::from(qualifies));
                for id in tokens {
                    assert_eq!(
                        g.state.objects[id as usize].card,
                        Card::from_catalogue_id(5414)
                    );
                    assert_eq!(stats(&g, id), (2, 2));
                }
            }
            assert_eq!(
                g.state.players[p.other().index()].life,
                if mine { 19 } else { 20 }
            );
            assert_eq!(g.object_view(phased).zone, Zone::PhasedOut);
        }
    }
}
#[test]
fn changing_mountain_count_controller_and_active_player_immediately_updates_the_full_bonus() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Sardian Cliffstomper", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut g, p, "Mountain", Zone::Battlefield);
    }
    let fourth = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    let fifth = put(&mut g, p.other(), "Mountain", Zone::Battlefield);
    put(&mut g, p, "Forest", Zone::Battlefield);
    assert_eq!(stats(&g, source), (0, 4));
    g.record_control(g.object_ref(fourth), p, None);
    assert_eq!(stats(&g, source), (4, 4));
    g.record_control(g.object_ref(fifth), p, None);
    assert_eq!(stats(&g, source), (5, 4));
    let saved = g.snapshot();
    g.state.active = p.other();
    assert_eq!(stats(&g, source), (0, 4));
    g.restore(&saved).unwrap();
    g.phase_out_batch(&[fourth, fifth]);
    assert_eq!(stats(&g, source), (0, 4));
}
#[test]
fn control_changes_phase_and_ability_removal_switch_both_sides_of_the_continuous_rule() {
    let card = Card::from_name("Mishra's Domination").unwrap();

    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let target = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let aura = spawn(&mut game, player, card, Zone::Hand);
        cast(&mut game, aura, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(stats(&game, target), (2, 2));
        assert!(game.combat_restricted(target, false));
        assert!(!game.combat_restricted(target, true));
        let checkpoint = game.snapshot();
        let aura_ref = game.object_ref(aura);
        let target_ref = game.object_ref(target);
        game.record_control(target_ref, player, None);
        assert_eq!(stats(&game, target), (4, 4));
        assert!(!game.combat_restricted(target, false));
        game.record_control(aura_ref, player.other(), None);
        assert_eq!(stats(&game, target), (2, 2));
        assert!(game.combat_restricted(target, false));
        game.phase_out_batch(&[aura]);
        assert!(!game.combat_restricted(target, false));
        game.restore(&checkpoint).unwrap();
        let mut blank_target = game.clone();
        blank_target.remove_abilities_exact(
            &[target_ref],
            aura_ref,
            player,
            AnimationDuration::EndOfTurn,
        );
        assert!(blank_target.combat_restricted(target, false));
        game.remove_abilities_exact(
            &[aura_ref],
            target_ref,
            player.other(),
            AnimationDuration::EndOfTurn,
        );
        assert!(!game.combat_restricted(target, false));
        game.record_control(target_ref, player, None);
        assert_eq!(stats(&game, target), (2, 2));
    }
}
fn packet(game: &mut Game, source: CardId, target: Target, combat: bool, preventable: bool) {
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(source),
        target,
        amount: 1,
        combat,
        preventable,
    }]);
    game.advance_replacements(true);
}

#[test]
fn matching_colors_or_types_raise_damage_only_to_opposing_recipients() {
    let candy = Card::from_name("Candy Trail").unwrap();

    let p = Player::P1;
    let mut game = scenario(p);
    put(&mut game, p, "Mechanized Warfare", Zone::Battlefield);
    let artifact = spawn(&mut game, p, candy, Zone::Battlefield);
    let red = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let green = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    packet(&mut game, artifact, Target::Player(p.other()), false, true);
    packet(&mut game, red, Target::Card(enemy), true, true);
    packet(&mut game, green, Target::Player(p.other()), true, true);
    packet(&mut game, red, Target::Player(p), false, true);
    packet(&mut game, enemy, Target::Player(p), true, true);
    assert_eq!(game.state.objects[enemy as usize].damage, 2);
    assert_eq!(game.state.players[p.index()].life, 18);
    assert_eq!(game.state.players[p.other().index()].life, 17);
    let spell = put(&mut game, p, "Shock", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 14);
}
#[test]
fn the_draw_uses_the_legal_permanent_and_only_that_object_changes_control() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Fateful Handoff", Zone::Hand);
    let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast(&mut g, spell, Some(Target::Card(giant)));
    let mut stale = g.clone();
    stale.move_object(giant, Zone::Exile);
    stale.move_object(giant, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(stale.object_view(giant).controller, p);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 4);
    assert_eq!(g.object_view(giant).controller, p.other());
    g.finish_cleanup();
    assert_eq!(g.object_view(giant).controller, p.other());
}
#[test]
fn graveyard_discount_counts_four_nonbasics_under_actual_control_and_preserves_colored_cost() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let card = put(&mut game, player, "Razorlash Transmogrant", Zone::Graveyard);
    let action = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    for _ in 0..3 {
        put(&mut game, opponent, "Evolving Wilds", Zone::Battlefield);
    }
    put(&mut game, opponent, "Swamp", Zone::Battlefield);
    let last = put(&mut game, player, "Evolving Wilds", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 2, 0, 0, 0];
    reject(&mut game, action.clone());
    let mut full = game.clone();
    full.state.players[player.index()].mana[5] = 4;
    act(&mut full, action.clone());
    pay(&mut full);
    assert_eq!(full.state.players[player.index()].mana, [0; 6]);
    game.record_control(game.object_ref(last), opponent, None);
    let mut missing_black = game.clone();
    missing_black.state.players[player.index()].mana = [0, 0, 1, 0, 0, 4];
    reject(&mut missing_black, action.clone());
    let mut phased = game.clone();
    phased.phase_out_batch(&[last]);
    reject(&mut phased, action.clone());
    act(&mut game, action);
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    settle(&mut game);
    assert_eq!(game.object_view(card).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    assert!(game.keywords(card).contains(Keywords::CANT_BLOCK));
}
#[test]
fn noncreature_artifacts_gain_haste_and_only_the_same_incarnation_is_sacrificed() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Arms Race", Zone::Battlefield);
    let bow = put(&mut game, player, "Short Bow", Zone::Hand);
    let wrong = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    br_activate(&mut game, spell, 0);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(game.effect_choice_view(player.other()).is_none());
    let bad = Action::PutHandPermanent {
        object: game.object_ref(wrong),
    };
    reject(&mut game, bad);
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineHandEntry);
    settle(&mut declined);
    assert_eq!(declined.object_view(bow).zone, Zone::Hand);
    assert!(declined.observe(player).delayed_sacrifices.is_empty());

    let good = Action::PutHandPermanent {
        object: game.object_ref(bow),
    };
    act(&mut game, good);
    settle(&mut game);
    assert_eq!(game.object_view(bow).zone, Zone::Battlefield);
    assert!(game.keywords(bow).contains(Keywords::HASTE));
    assert!(!game.object_view(bow).is_creature());
    game.move_object(spell, Zone::Exile);
    let returned = game.object_ref(bow);
    let mut blinked = game.clone();
    blinked.move_object(bow, Zone::Exile);
    blinked.move_object(bow, Zone::Battlefield);
    assert_ne!(blinked.object_ref(bow), returned);
    assert!(!blinked.keywords(bow).contains(Keywords::HASTE));
    for branch in [&mut game, &mut blinked] {
        branch.state.active = player.other();
        branch.state.priority = player.other();
        branch.state.step = Step::Main2;
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        settle(branch);
    }
    assert_eq!(game.object_view(bow).zone, Zone::Graveyard);
    assert_eq!(blinked.object_view(bow).zone, Zone::Battlefield);
}
#[test]
fn two_dealers_produce_distinct_optional_draws_and_a_departed_dealer_uses_lki() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Gix, Yawgmoth Praetor",
        Zone::Battlefield,
    );
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let events = [
        (first, opponent, true),
        (second, opponent, true),
        (second, opponent, false),
        (first, player, true),
    ]
    .map(|(source, recipient, combat)| DamageEvent {
        source: game.damage_source(source),
        target: Target::Player(recipient),
        amount: 1,
        preventable: true,
        combat,
    });
    game.apply_damage_batch(&events);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    let dealer = game
        .state
        .stack
        .last()
        .unwrap()
        .damage_event
        .unwrap()
        .dealer
        .unwrap();
    game.record_control(dealer, opponent, None);
    let mut departed = game.clone();
    departed.move_object(dealer.card, Zone::Graveyard);
    for branch in [&mut game, &mut departed] {
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        assert_eq!(
            branch.state.pending,
            Pending::ResolutionLife { player: opponent }
        );
        let previous = branch.state.players[opponent.index()].life;
        act(branch, Action::PayResolutionLife);
        assert_eq!(branch.state.players[opponent.index()].life, previous - 1);
        assert_eq!(
            branch.state.players[opponent.index()].cards_drawn_this_turn,
            1
        );
        act(branch, Action::Pass);
        act(branch, Action::Pass);
        assert_eq!(branch.state.pending, Pending::ResolutionLife { player });
        act(branch, Action::DeclineResolutionLife);
        settle(branch);
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            0
        );
    }
}
fn pay_packet(game: &mut Game, selected: &[CardId]) {
    let mut next = 0;
    for _ in 0..15 {
        if game.state.announcing.is_none() {
            assert_eq!(next, selected.len());
            return;
        }
        if matches!(game.state.pending, Pending::AdditionalCost { .. }) {
            let choice = Action::ChooseAdditionalCost {
                object: game.object_ref(selected[next]),
            };
            assert!(
                game.observe(game.actor().unwrap().other())
                    .additional_cost
                    .is_none()
            );
            act(game, choice);
            next += 1;
        } else {
            choose(game, |action| {
                matches!(
                    action,
                    Action::PayCosts { .. }
                        | Action::ChooseCastCost { .. }
                        | Action::BeginOrderedCosts
                        | Action::FinishTargets
                )
            });
        }
    }
    panic!("cost payment did not complete");
}

#[test]
fn choose_x_before_the_target_and_pay_exact_discards_for_a_private_owned_branch() {
    let player = Player::P1;
    let opp = player.other();
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Gix, Yawgmoth Praetor",
        Zone::Battlefield,
    );
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let costs =
        ["Swamp", "Forest", "Mountain"].map(|name| put(&mut game, player, name, Zone::Hand));
    let not_in_offer = put(&mut game, opp, "Hill Giant", Zone::Exile);
    let land = put(&mut game, opp, "Forest", Zone::Library);
    let another_land = put(&mut game, opp, "Island", Zone::Library);
    let conviction = put(&mut game, opp, "Corrupted Conviction", Zone::Library);
    game.state.players[player.index()].mana = [0, 0, 3, 0, 0, 4];

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(
        game.x_choice().unwrap().intervals,
        [XInterval {
            minimum: 0,
            maximum: 3
        }]
    );
    reject(&mut game, Action::ChooseX { value: 4 });
    let save = game.snapshot();
    let mut zero = game.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    act(
        &mut zero,
        Action::ChooseTarget {
            target: Target::Player(opp),
        },
    );
    pay_packet(&mut zero, &[]);
    settle(&mut zero);
    assert_eq!(zero.object_view(conviction).zone, Zone::Library);
    assert_eq!(zero.state.players[player.index()].mana, [0; 6]);

    let revision = game.revision();
    let x = Action::ChooseX { value: 3 };
    let index = game.legal_actions().iter().position(|a| *a == x).unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, revision, index).unwrap();
    act(&mut game, x);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&save).unwrap();
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opp),
        },
    );
    pay_packet(&mut game, &costs);
    assert_eq!(
        game.state
            .stack
            .last()
            .unwrap()
            .paid_additional_cost
            .as_ref()
            .unwrap()
            .count,
        3
    );
    assert!(
        costs
            .iter()
            .all(|id| game.object_view(*id).zone == Zone::Graveyard)
    );
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player });

    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    settle(&mut decline);
    for id in [conviction, land, another_land] {
        assert_eq!(decline.object_view(id).zone, Zone::Exile);
    }
    reject(&mut decline, Action::PlayLand { card: land });
    let cast = |g: &Game, id| Action::CastExiledDuringResolution {
        object: g.object_ref(id),
        face: CastFace::Normal,
    };
    let stale = cast(&game, not_in_offer);
    reject(&mut game, stale);
    let mut off_turn = game.clone();
    off_turn.state.active = opp;
    reject(&mut off_turn, Action::PlayLand { card: land });
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).controller, player);
    assert_eq!(game.object_view(land).owner, opp);
    assert_eq!(game.state.pending, Pending::ResolutionCasts { player });
    reject(&mut game, Action::PlayLand { card: another_land });
    let start = cast(&game, conviction);
    act(&mut game, start);
    pay_packet(&mut game, &[other]);
    assert_eq!(game.object_view(other).zone, Zone::Graveyard);
    let paid = game.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(paid.origin, Zone::Exile);
    assert_eq!(paid.payment, [0; 6]);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    act(&mut game, Action::FinishResolutionCasts);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(game.object_view(another_land).zone, Zone::Exile);
}
#[test]
fn an_aura_can_attach_only_to_a_permanent_already_on_the_battlefield() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.create_tokens(player, Card::from_catalogue_id(5296), 2, false);
    let aura = put(&mut game, player, "Pacifism", Zone::Library);
    let giant = put(&mut game, player, "Hill Giant", Zone::Library);
    let spell = put(&mut game, player, "Over the Top", Zone::Hand);
    cast(&mut game, spell, None);
    let mut no_recipient = game.clone();
    settle(&mut no_recipient);
    assert_eq!(no_recipient.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(no_recipient.object_view(giant).zone, Zone::Battlefield);

    let old = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let second = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(matches!(game.state.pending, Pending::AuraEntry { .. }));
    let observer = game.observe(player.other());
    assert!(observer.revealed_library_batch.iter().any(|v| v.id == aura));
    assert!(
        observer
            .revealed_library_batch
            .iter()
            .any(|v| v.id == giant)
    );
    let bad = Action::ChooseAuraAttachment {
        object: game.object_ref(giant),
    };
    reject(&mut game, bad);
    let before = game.snapshot();
    let good = Action::ChooseAuraAttachment {
        object: game.object_ref(old),
    };
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &good)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, good);
    assert_eq!(indexed.snapshot(), game.snapshot());
    indexed.restore(&before).unwrap();
    let alternative = Action::ChooseAuraAttachment {
        object: indexed.object_ref(second),
    };
    act(&mut indexed, alternative);
    settle(&mut indexed);
    assert_eq!(
        indexed.object_view(aura).attached_to,
        Some(indexed.object_ref(second))
    );
    assert!(indexed.observe(player).revealed_library_batch.is_empty());
}
#[test]
fn raze_destroys_artifacts_and_draws_only_for_mana_value_one_or_less() {
    let p = Player::P0;
    for (name, draw) in [("Soul-Guide Lantern", 1), ("Goldvein Pick", 0)] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Raze to the Ground", Zone::Hand);
        let target = put(&mut g, p.other(), name, Zone::Battlefield);
        cast(&mut g, spell, Some(Target::Card(target)));
        assert!(
            g.state
                .stack
                .last()
                .unwrap()
                .source
                .unwrap()
                .card
                .cannot_be_countered()
        );
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draw);
    }
}
