use crate::decision_forks::opening_order;
use rustmage::{
    Action, Card, Config, DecisionKind, DeckRules, Hypothesis, OutsideGameConfig, OutsideGameMode,
    Player::{P0, P1},
    SearchGame, Zone, policy,
};

const AVATAR: &str = "North Wind Avatar";
const EXTRAPOLATE: &str = "Extrapolate the Impossible";

#[test]
fn outside_self_fixture_only_overrides_the_selected_spell_while_active() {
    use rustmage_core::cards::{Effect, Instruction, test_counter_providers as fixtures};

    let spell = Card::from_name(EXTRAPOLATE).unwrap();
    let ordinary = spell.effect();
    let land = Card::Forest.effect();
    assert_eq!(fixtures::outside_self_spell(spell), None);
    for (activate, templates) in [
        (
            fixtures::activate_outside_self as fn() -> fixtures::OutsideSelfGuard,
            fixtures::OUTSIDE_SELF_EFFECTS,
        ),
        (
            fixtures::activate_outside_self_chain,
            fixtures::OUTSIDE_SELF_CHAIN,
        ),
    ] {
        let guard = activate();
        assert!(matches!(
            spell.effect(),
            Effect::Spell(_, [Instruction::RevealTwoOutsideCardsWithSelf(actual)]) if *actual == templates
        ));
        assert_eq!(Card::Forest.effect(), land);
        drop(guard);
        assert_eq!(spell.effect(), ordinary);
    }
}

fn decks(spell: &str) -> [Vec<Card>; 2] {
    let mut main = if spell == AVATAR {
        let mut lands = vec![Card::Island; 10];
        lands[0] = Card::Mountain;
        lands
    } else {
        vec![Card::Swamp; 7]
    };
    main.push(Card::from_name(spell).unwrap());
    let opponent = vec![Card::Forest; main.len()];
    [main, opponent]
}

fn outside(cards: &[Card]) -> OutsideGameConfig {
    OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [cards.to_vec(), vec![]],
    }
}

fn resolve_to_choice(spell: &str, pool: Option<&[Card]>) -> SearchGame {
    let config = Config {
        decks: decks(spell),
        seed: 7,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    };
    let mut live = match pool {
        Some(cards) => SearchGame::new_with_outside(config, outside(cards)),
        None => SearchGame::new(config),
    }
    .unwrap();
    for _ in 0..300 {
        let game = live.game();
        let actor = game.actor().expect("game ended before the outside choice");
        if game.decision_kind() == Some(DecisionKind::OutsideGameChoice) {
            assert_eq!(actor, P0);
            return live;
        }
        let actions = game.legal_actions();
        // Play the single Mountain as soon as it is available.
        let index = actions
            .iter()
            .position(|a| *a == Action::PlayLand { card: 0 })
            .unwrap_or_else(|| policy::smoke_index(game, &actions));
        live.apply_index(actor, game.revision(), index).unwrap();
    }
    panic!("{spell} did not resolve");
}

fn fork(parent: &SearchGame, spell: &str, pool: Option<&[Card]>) -> SearchGame {
    let game = parent.game();
    let viewer = game.actor().unwrap();
    let position = parent.search_position(viewer, game.revision()).unwrap();
    for frame in position.frames().filter(|f| f.actor() != Some(viewer)) {
        assert!(frame.action().is_none());
        assert!(frame.legal_action_space().is_none());
    }
    let mut hypothesis = Hypothesis::new(decks(spell), 17, vec![])
        .with_opening_order(opening_order(&position))
        .infer_opponent_actions();
    if let Some(cards) = pool {
        hypothesis = hypothesis.with_outside(outside(cards));
    }
    let branch = SearchGame::from_hypothesis(&position, hypothesis, 29).unwrap();
    assert_eq!(branch.game().actor(), Some(viewer));
    assert_eq!(branch.game().legal_actions(), game.legal_actions());
    branch
}

#[test]
fn unconfigured_outside_choices_fork_before_and_after_decline_for_both_seats() {
    for spell in [EXTRAPOLATE, AVATAR] {
        let live = resolve_to_choice(spell, None);
        let before = live.game().snapshot();
        let mut branch = fork(&live, spell, None);
        branch.apply(P0, Action::DeclineOutsideCards).unwrap();
        assert_eq!(branch.game().decision_kind(), Some(DecisionKind::Priority));
        assert!(branch.game().observe(P0).outside_choice.is_none());
        let mut after = fork(&branch, spell, None);
        after.apply(P0, Action::Pass).unwrap();
        assert_eq!(after.game().actor(), Some(P1));
        fork(&after, spell, None).apply(P1, Action::Pass).unwrap();
        assert_eq!(live.game().snapshot(), before);
    }
}

#[test]
fn extrapolate_forks_during_selection_and_after_revealing_the_pair() {
    let pool = [Card::Forest, Card::Plains, Card::Island];
    let mut live = resolve_to_choice(EXTRAPOLATE, Some(&pool));
    live.apply(P0, Action::ChooseOutsideCard { index: 0 })
        .unwrap();
    let private = live.game().observe(P1).outside_choice.unwrap();
    assert!(private.first.is_none() && private.pool.is_none() && private.revealed.is_none());
    let mut branch = fork(&live, EXTRAPOLATE, Some(&pool));
    branch
        .apply(P0, Action::ChooseOutsideCard { index: 1 })
        .unwrap();
    assert_eq!(branch.game().actor(), Some(P1));
    let public = branch.game().observe(P1).outside_choice.unwrap();
    assert_eq!(public.revealed, Some([Card::Forest, Card::Plains]));
    assert!(public.pool.is_none() && public.first.is_none());

    // The other seat sees the pair, but neither the private indices nor the
    // third card. A different pool and selection history must also work.
    let alternative = [Card::Plains, Card::Mountain, Card::Forest];
    let mut chooser = fork(&branch, EXTRAPOLATE, Some(&alternative));
    let saved = chooser.snapshot();
    for index in [0, 1] {
        chooser
            .apply(P1, Action::ChooseOutsideRevealed { index })
            .unwrap();
        assert_eq!(chooser.game().actor(), Some(P0));
        let view = chooser.game().observe(P1);
        assert!(view.objects.iter().any(|o| {
            o.owner == P0 && o.zone == Zone::Hand && o.card == pool[usize::from(index)]
        }));
        assert_eq!(
            view.known_outside.unwrap()[0],
            vec![pool[1 - usize::from(index)]]
        );
        chooser.restore(&saved).unwrap();
    }
    assert_eq!(live.game().actor(), Some(P0));
    assert!(
        live.game()
            .legal_actions()
            .contains(&Action::CancelOutsideCard)
    );
}

#[test]
fn north_wind_avatar_allows_a_different_private_admission_in_the_opponents_fork() {
    let mut live = resolve_to_choice(AVATAR, Some(&[Card::Forest]));
    live.apply(P0, Action::ChooseOutsideCard { index: 0 })
        .unwrap();
    live.apply(P0, Action::Pass).unwrap();
    assert_eq!(live.game().actor(), Some(P1));
    let branch = fork(&live, AVATAR, Some(&[Card::Plains]));
    for (world, card) in [(&live, Card::Forest), (&branch, Card::Plains)] {
        let hand_card =
            |o: &rustmage::ObjectView| o.owner == P0 && o.zone == Zone::Hand && o.card == card;
        assert!(world.game().observe(P0).objects.iter().any(hand_card));
        assert!(!world.game().observe(P1).objects.iter().any(hand_card));
    }
}

#[test]
fn avatar_private_selections_cannot_steer_the_opponents_simulation() {
    let choose = |pool: &[Card], index| {
        let mut host = resolve_to_choice(AVATAR, Some(pool));
        host.apply(P0, Action::ChooseOutsideCard { index }).unwrap();
        host.apply(P0, Action::Pass).unwrap();
        host
    };
    let a = choose(&[Card::Forest, Card::Island], 0);
    let b = choose(&[Card::Mountain, Card::Swamp], 1);
    let before = [a.snapshot(), b.snapshot()];
    assert!(before[0] != before[1]);
    let root = |host: &SearchGame| host.search_position(P1, host.game().revision()).unwrap();
    assert_eq!(root(&a), root(&b));

    let sample = [Card::Plains, Card::Forest];
    let mut left = fork(&a, AVATAR, Some(&sample));
    let mut right = fork(&b, AVATAR, Some(&sample));
    for _ in 0..300 {
        assert!(left.snapshot() == right.snapshot());
        let Some(actor) = left.game().actor() else {
            break;
        };
        let step = |world: &mut SearchGame| {
            let view = world.game().observe(actor);
            let choice = policy::smoke_index_from_observation(&view, &view.actions);
            let score = view.players[1].life - view.players[0].life;
            world
                .apply_index(actor, world.game().revision(), choice)
                .unwrap();
            (choice, score)
        };
        assert_eq!(step(&mut left), step(&mut right));
    }
    assert!(left.game().outcome().is_some());
    assert_eq!(left.game().outcome(), right.game().outcome());
    assert!([a.snapshot(), b.snapshot()] == before);
}
