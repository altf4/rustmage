//! Individual draws inherit only their own replacement chain.
use crate::{forks::branch, passes, support::*};
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const EMPTY: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::DoubleDrawAndLoseOneLifeWithEmptyHand],
    }],
    ..CardRules::EMPTY
};
const REDIRECT: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceOpponentDrawExceptFirstWithOwnDraw],
    }],
    ..CardRules::EMPTY
};
const ONE: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::draw(1)]),
    ..CardRules::EMPTY
};
fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn draw_spell(game: &mut Game, player: Player, name: &str) {
    let spell = put(game, player, name, Zone::Hand);
    cast(game, spell, None);
    passes(game);
}

fn draws(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].cards_drawn_this_turn
}

#[test]
fn nested_empty_hand_draws_pause_before_both_losses_then_resume_the_original_batch() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EMPTY)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let sources = [(); 2].map(|()| {
            let id = put(&mut game, p, "Hill Giant", Zone::Battlefield);
            game.object_ref(id)
        });
        put(&mut game, p, "Lorehold, the Historian", Zone::Battlefield);
        let first = put(&mut game, p, "Shock", Zone::Library);
        draw_spell(&mut game, p, "Divination");
        assert_eq!(
            game.observe(p.other())
                .draw_replacement
                .unwrap()
                .empty_hand_sources,
            sources
        );
        let choose = Action::ChooseEmptyHandDrawReplacement { source: sources[1] };
        let checkpoint = game.snapshot();
        assert_eq!(
            game.apply(p.other(), choose.clone()),
            Err(Error::WrongActor)
        );
        assert_eq!(game.snapshot(), checkpoint);
        reject(&mut game, Action::ChooseDrawRedirect { source: sources[0] });
        branch(&mut game, choose);
        assert_eq!(draws(&game, p), 1);
        assert_eq!(game.state.players[p.index()].life, 20);
        assert_eq!(
            game.observe(p).miracle.unwrap().object,
            game.object_ref(first)
        );
        assert!(game.observe(p.other()).miracle.is_none());
        assert!(
            game.observe(p.other())
                .objects
                .iter()
                .all(|o| o.id != first)
        );
        branch(&mut game, Action::DeclineMiracle);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(game.hand_count(p), 4);
        assert_eq!(draws(&game, p), 4);
        assert_eq!(game.state.players[p.index()].life, 18);
    }
}

#[test]
fn life_loss_follows_its_two_redirected_draws_before_the_next_original_draw() {
    const COSTLY_DRAW: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::DrawAndLoseLife(AmountValue::Fixed(2))],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &EMPTY),
        (named("Bear Cub"), &REDIRECT),
        (named("Opt"), &COSTLY_DRAW),
    ]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    let empty = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let thief = put(&mut game, q, "Bear Cub", Zone::Battlefield);
    let expand = Action::ChooseEmptyHandDrawReplacement {
        source: game.object_ref(empty),
    };
    let steal = Action::ChooseDrawRedirect {
        source: game.object_ref(thief),
    };
    draw_spell(&mut game, p, "Opt");
    let mut stolen = game.clone();
    branch(&mut stolen, steal.clone());
    branch(&mut stolen, steal.clone());
    assert_eq!((draws(&stolen, p), draws(&stolen, q)), (0, 2));
    assert_eq!(stolen.state.players[p.index()].life, 18);

    branch(&mut game, expand);
    assert_eq!(game.actor(), Some(p));
    assert_eq!((draws(&game, p), draws(&game, q)), (0, 2));
    assert_eq!(game.state.players[p.index()].life, 19);
    assert_eq!(game.state.players[q.index()].life, 20);
    branch(&mut game, steal);
    assert_eq!((draws(&game, p), draws(&game, q)), (0, 3));
    assert_eq!(game.state.players[p.index()].life, 17);
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn both_drawers_order_unused_redirects_and_an_opposing_pair_returns_each_draw() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REDIRECT)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    let [own, other] = [p, q].map(|player| {
        [(); 2].map(|()| {
            let id = put(&mut game, player, "Hill Giant", Zone::Battlefield);
            game.object_ref(id)
        })
    });
    draw_spell(&mut game, p, "Divination");
    for i in 0..2 {
        assert_eq!(game.actor(), Some(p));
        assert_eq!(
            game.observe(q).draw_replacement.unwrap().redirect_sources,
            other
        );
        branch(&mut game, Action::ChooseDrawRedirect { source: other[i] });
        assert_eq!(game.actor(), Some(q));
        assert_eq!(
            game.observe(p).draw_replacement.unwrap().redirect_sources,
            own
        );
        reject(&mut game, Action::ChooseDrawRedirect { source: other[i] });
        branch(&mut game, Action::ChooseDrawRedirect { source: own[i] });
        // The remaining one on each side applies automatically.
        assert_eq!((draws(&game, p), draws(&game, q)), (i as u64 + 1, 0));
    }
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn doubling_and_empty_hand_choices_have_distinct_descendants() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EMPTY), (named("Opt"), &ONE)]);
    let p = Player::P0;
    let mut root = scenario(p);
    let empty = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    let double = put(
        &mut root,
        p,
        "Mr. Spock, Science Officer",
        Zone::Battlefield,
    );
    draw_spell(&mut root, p, "Opt");
    let expand = Action::ChooseEmptyHandDrawReplacement {
        source: root.object_ref(empty),
    };
    let twice = Action::ChooseDrawReplacement {
        source: root.object_ref(double),
    };
    let saved = root.snapshot();
    let mut a = root.clone();
    let mut b = root.clone();
    drop(root);
    branch(&mut a, expand.clone());
    branch(&mut b, twice);
    assert_eq!(a.hand_count(p), 4);
    assert_eq!(b.hand_count(p), 3);
    for g in [&a, &b] {
        assert_eq!(g.state.players[p.index()].life, 19);
    }
    b.restore(&saved).unwrap();
    act(&mut b, expand);
    assert_eq!(a.snapshot(), b.snapshot());
}

#[test]
fn a_stolen_draw_uses_the_actual_drawers_library_history_and_private_reveal() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REDIRECT)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    put(&mut game, q, "Hill Giant", Zone::Battlefield);
    put(&mut game, q, "Lorehold, the Historian", Zone::Battlefield);
    let top = put(&mut game, q, "Shock", Zone::Library);
    for card in game.state.players[p.index()].library.clone() {
        game.move_object(card, Zone::Exile);
    }
    draw_spell(&mut game, p, "Divination");
    assert_eq!(game.actor(), Some(q));
    assert_eq!(
        game.observe(q).miracle.unwrap().object,
        game.object_ref(top)
    );
    assert!(game.observe(p).miracle.is_none());
    assert!(game.observe(p).objects.iter().all(|o| o.id != top));
    branch(&mut game, Action::DeclineMiracle);
    assert_eq!((draws(&game, p), draws(&game, q)), (0, 2));
    assert_eq!(game.hand_count(q), 2);
    assert!(!game.state.players[p.index()].attempted_empty_draw);
    assert_eq!(game.outcome(), None);
}

#[test]
fn the_first_successful_draw_in_each_own_draw_step_is_exempt() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REDIRECT), (named("Opt"), &ONE)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    game.begin_step(Step::Upkeep);
    game.state.players[p.index()].mana = [8; 6];
    draw_spell(&mut game, p, "Opt");
    let thief = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    draw_spell(&mut game, p, "Opt");
    assert_eq!((draws(&game, p), draws(&game, q)), (1, 1));
    let replaced = game.top_library_card(p).unwrap();
    game.replace_next_draw_with_top_exile_play(p, game.object_ref(thief));
    passes(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.object_view(replaced).zone, Zone::Exile);
    assert!(!game.state.players[p.index()].drew_in_own_draw_step);
    game.state.players[p.index()].mana = [8; 6];
    draw_spell(&mut game, p, "Opt");
    assert!(game.state.players[p.index()].drew_in_own_draw_step);
    assert_eq!((draws(&game, p), draws(&game, q)), (2, 1));
    draw_spell(&mut game, p, "Opt");
    assert_eq!((draws(&game, p), draws(&game, q)), (2, 2));
    game.begin_step(Step::Draw);
    game.draw_for_turn();
    assert_eq!((draws(&game, p), draws(&game, q)), (3, 2));
}

#[test]
fn prohibited_draws_are_checked_before_and_after_redirection_and_between_children() {
    let _rules =
        fixture_rules::activate(&[(Card::HillGiant, &EMPTY), (named("Bear Cub"), &REDIRECT)]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    put(&mut game, p, "Hill Giant", Zone::Battlefield);
    put(&mut game, q, "Spirit of the Labyrinth", Zone::Battlefield);
    draw_spell(&mut game, p, "Divination");
    assert_eq!(game.hand_count(p), 1);
    assert_eq!(game.state.players[p.index()].life, 19);
    put(&mut game, q, "Bear Cub", Zone::Battlefield);
    draw_spell(&mut game, p, "Divination");
    assert_eq!((draws(&game, p), draws(&game, q)), (1, 0));

    let mut game = scenario(p);
    put(&mut game, q, "Bear Cub", Zone::Battlefield);
    put(&mut game, q, "Spirit of the Labyrinth", Zone::Battlefield);
    draw_spell(&mut game, p, "Divination");
    assert_eq!((draws(&game, p), draws(&game, q)), (0, 1));
}

#[test]
fn stolen_draws_do_not_credit_the_original_player_but_they_still_discard() {
    const LOOT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[
                Instruction::DrawRemembered(AmountValue::Fixed(1)),
                Instruction::LoseLifeRememberedDraws,
                Instruction::discard(1),
            ],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REDIRECT), (named("Opt"), &LOOT)]);
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let discard = put(&mut game, p, "Island", Zone::Hand);
    put(&mut game, p, "Mountain", Zone::Hand);
    draw_spell(&mut game, p, "Opt");
    assert_eq!(game.actor(), Some(p));
    assert_eq!(game.state.players[p.index()].life, 20);
    assert_eq!((draws(&game, p), draws(&game, q)), (0, 1));
    branch(&mut game, Action::Discard { card: discard });
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!((game.hand_count(p), game.hand_count(q)), (1, 1));
}

#[test]
fn replacement_menus_meter_a_single_scan_over_many_sources() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REDIRECT)]);
    let p = Player::P0;
    for count in [40, 171] {
        let mut game = scenario(p);
        let sources = (0..count)
            .map(|_| {
                let id = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
                game.object_ref(id)
            })
            .collect::<Vec<_>>();
        draw_spell(&mut game, p, "Divination");
        let budget = 100 * game.state.objects.len();
        Game::limit_next_legality_check(budget);
        let choice = game
            .check_work(|| game.draw_replacement_view())
            .unwrap()
            .unwrap();
        assert_eq!(choice.redirect_sources, sources);
        Game::limit_next_legality_check(budget);
        let legal = game.legal_actions();
        assert_eq!(
            legal
                .iter()
                .filter(|action| matches!(action, Action::ChooseDrawRedirect { .. }))
                .count(),
            count
        );
        reject(
            &mut game,
            Action::ChooseDrawReplacement {
                source: sources[count - 1],
            },
        );
    }
}

#[test]
fn a_skipped_draw_still_completes_the_enclosing_loss_then_rechecks_the_empty_hand() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &EMPTY)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let empty = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let skip = put(&mut game, p, "Living Conundrum", Zone::Battlefield);
    for id in game.state.players[p.index()].library.clone() {
        game.move_object(id, Zone::Exile);
    }
    draw_spell(&mut game, p, "Divination");
    let expand = Action::ChooseEmptyHandDrawReplacement {
        source: game.object_ref(empty),
    };
    let skip = Action::ChooseSkipEmptyDrawReplacement {
        source: game.object_ref(skip),
    };
    branch(&mut game, expand);
    assert_eq!(game.state.players[p.index()].life, 19);
    assert_eq!(draws(&game, p), 0);
    branch(&mut game, skip);
    assert_eq!(game.state.players[p.index()].life, 19);
    assert!(!game.state.players[p.index()].attempted_empty_draw);
    assert_eq!(game.state.pending, Pending::Priority);
}

#[test]
fn each_skip_preserves_the_one_shot_for_the_next_draw_choice() {
    let p = Player::P0;
    let q = p.other();
    let mut game = scenario(p);
    for player in [p, q] {
        for id in game.state.players[player.index()].library.clone() {
            game.move_object(id, Zone::Exile);
        }
    }
    let skip = put(&mut game, p, "Living Conundrum", Zone::Battlefield);
    let source = put(&mut game, q, "Hill Giant", Zone::Battlefield);
    let skip = game.object_ref(skip);
    let source = game.object_ref(source);
    game.replace_next_draw_with_top_exile_play(p, source);
    draw_spell(&mut game, p, "Rowdy Research");
    for _ in 0..3 {
        let choice = game.observe(p).draw_replacement.unwrap();
        assert_eq!(choice.skip_empty_sources, [skip]);
        assert_eq!(choice.exile_sources, [source]);
        branch(
            &mut game,
            Action::ChooseSkipEmptyDrawReplacement { source: skip },
        );
    }
    assert_eq!(game.state.pending, Pending::Priority);
    assert!(!game.state.players[p.index()].attempted_empty_draw);
    let card = put(&mut game, p, "Forest", Zone::Library);
    game.draw_many_interruptible(p, 1);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
    assert_eq!(draws(&game, p), 0);
}

#[test]
fn forced_redirects_coalesce_only_after_the_recipient_runs_out_of_draws() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &REDIRECT)]);
    let p = Player::P1;
    let q = p.other();
    let mut game = scenario(p);
    put(&mut game, q, "Hill Giant", Zone::Battlefield);
    put(&mut game, q, "Living Conundrum", Zone::Battlefield);
    let size = game.state.players[q.index()].library.len();
    let finished = game
        .check_work(|| {
            let mut fork = game.clone();
            fork.draw_many_interruptible(p, u128::MAX);
            fork
        })
        .expect("redirected skipped draws must take bounded work");
    assert_eq!(finished.hand_count(q), size);
    assert_eq!((draws(&finished, p), draws(&finished, q)), (0, size as u64));
    assert!(
        finished
            .state
            .players
            .iter()
            .all(|s| !s.attempted_empty_draw)
    );
    assert_eq!(finished.state.pending, Pending::Priority);
}
