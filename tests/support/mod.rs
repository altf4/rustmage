//! Shared white-box scenario fixtures for integration targets. They are compiled
//! only by tests; ordinary consumers do not enable the core fixture feature.
#![allow(dead_code)]
use rustmage_core::cards::*;
use rustmage_core::engine::*;

/// Prevent one exact object's movement for the duration of a scenario branch.
pub(crate) fn with_prevented_zone_move(object: ObjectRef, run: impl FnOnce()) {
    struct Restore(Option<ObjectRef>);
    impl Drop for Restore {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.set(self.0);
        }
    }
    let _restore = Restore(zone_replacements::TEST_PREVENT_ZONE_MOVE.replace(Some(object)));
    run();
}

/// Inspect the payment world after one real entry transaction. Scenarios
/// supply every player decision explicitly. Never search future entries.
pub(crate) trait AfterEntries {
    fn after_entries(
        &self,
        moves: Vec<entries::EntryMove>,
        actions: &[Action],
        inspect: &mut dyn FnMut(&funding::FundingState<'_>) -> bool,
    ) -> bool;
    fn entry_guard(&self, guard: StepGuard, movement: &entries::EntryMove) -> bool;
    fn entry_tapped(&self, movement: &entries::EntryMove) -> bool;
}

impl AfterEntries for funding::FundingState<'_> {
    #[track_caller]
    fn after_entries(
        &self,
        moves: Vec<entries::EntryMove>,
        actions: &[Action],
        inspect: &mut dyn FnMut(&funding::FundingState<'_>) -> bool,
    ) -> bool {
        let mut game = self.projected_event_game();
        game.stage_entries(moves, None);
        game.advance_entries();
        for action in actions {
            act(&mut game, action.clone());
        }
        if game.state.replacements.is_some() {
            game.advance_replacements(false);
        }
        assert!(
            game.state.entry_batch.is_none(),
            "supply the entry decision {:?}",
            game.state.pending
        );
        let goal = funding::FundingGoal {
            actor: self.actor,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        };
        inspect(&funding::FundingState::from_game(&game, &goal))
    }

    fn entry_guard(&self, guard: StepGuard, movement: &entries::EntryMove) -> bool {
        self.projected_event_game().step_guard(
            guard,
            movement.controller,
            movement.before.reference,
            movement.tapped,
        )
    }

    fn entry_tapped(&self, movement: &entries::EntryMove) -> bool {
        self.projected_event_game()
            .enters_tapped_for(movement.before.id, movement.controller)
    }
}

pub(crate) fn scenario(p: Player) -> Game {
    let mut g = Game::new(Config {
        decks: [vec![Card::Forest; 7], vec![Card::Forest; 7]],
        seed: 20261023,
        starting_player: p,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    // Reset only the opening deck/hand. Fresh games have no registered sources.
    g.state.objects.clear();
    for player in &mut g.state.players {
        player.library.clear();
        player.cards_drawn_this_turn = 0;
        player.kept = true;
        player.mana = [8; 6];
    }
    g.state.pending = Pending::Priority;
    g.state.step = Step::Main1;
    g.state.turn = 3;
    g.state.active = p;
    g.state.priority = p;
    for owner in [Player::P0, Player::P1] {
        for _ in 0..8 {
            put(&mut g, owner, "Forest", Zone::Library);
        }
    }
    g
}

pub(crate) fn put(g: &mut Game, owner: Player, name: &str, zone: Zone) -> CardId {
    let card = Card::from_name(name).unwrap_or_else(|| panic!("unknown fixture {name}"));
    assert!(
        card.is_supported()
            || name == "Ghost Vacuum"
            || name == "Pyrrhic Strike"
            || name == "Spring-Loaded Sawblades"
            || name == "Braided Net"
            || name == "@test/manifest-observer",
        "unsupported fixture {name}"
    );
    spawn(g, owner, card, zone)
}

pub(crate) fn spawn(g: &mut Game, owner: Player, card: Card, zone: Zone) -> CardId {
    let id = g.state.objects.len() as CardId;
    g.state.objects.push(Object {
        copy_kind: CopyKind::None,
        card,
        owner,
        controller: owner,
        zone,
        generation: 0,
        phased_out_under: None,
        phased_out_indirectly: false,
        tapped: false,
        summoning_sick: false,
        flashback: false,
        entered_from_cast_spell: false,
        entered_kicked: false,
        cast_marker: None,
        damage: 0,
        damaged_this_turn: false,
        damage_dealt_this_turn: DamageDealtThisTurn::None,
        targeted_this_turn_by: 0,
        exerted_this_turn: false,
        incarnation_history: IncarnationHistory::EMPTY,
        deathtouch_since_sba: false,
        growth: Stats::default(),
        gained_keywords: Keywords::NONE,
        text_changes: Default::default(),
        counters: InitialCounters::default(),
        used_abilities: 0,
        loyalty_usage: LoyaltyUsage::UNUSED,
        class_level: 1,
        attached_to: None,
        attached_to_player: None,
    });
    match zone {
        Zone::Library => g.state.players[owner.index()].library.push(id),
        Zone::Battlefield => g.register_battlefield_sources(id),
        Zone::Graveyard => g.register_graveyard_sources(id),
        _ => (),
    }
    id
}

#[track_caller]
pub(crate) fn act(g: &mut Game, action: Action) {
    g.apply(g.actor().expect("nonterminal scenario"), action.clone())
        .unwrap_or_else(|error| panic!("{action:?}: {error:?}; pending {:?}", g.state.pending));
}

/// Exercise stored mana receipts independently of today's cast menu. Complex
/// producers are now priority-only. Check the complete activation through the
/// public path, then record its settled effects before the next priority/SBA
/// boundary so the rollback tests can inspect and replay individual receipts.
#[track_caller]
pub(crate) fn record_mana_receipt(g: &mut Game, action: Action) {
    record_mana_step(g, action);
    assert!(g.state.cast_rollback.as_ref().unwrap().capture.is_none());
}

/// A receipt may span one or more real player choices of mana color.
#[track_caller]
pub(crate) fn record_mana_step(g: &mut Game, action: Action) {
    assert!(
        g.state.pending == Pending::Priority
            || matches!(g.state.pending, Pending::EffectMana { .. })
                && matches!(action, Action::ChooseMana { .. })
                && g.state
                    .cast_rollback
                    .as_ref()
                    .is_some_and(|r| r.capture.is_some())
            || matches!(g.state.pending, Pending::PayCosts { .. })
                && g.state
                    .announcing
                    .as_ref()
                    .is_some_and(|a| a.production.is_some() || a.mana_output.is_some())
    );
    assert!(g.state.cast_rollback.is_some());
    assert!(matches!(
        action,
        Action::ChooseMana { .. }
            | Action::ActivateMana { .. }
            | Action::TapMana { .. }
            | Action::PayCosts { .. }
    ));
    let p = g.actor().unwrap();
    act(&mut g.clone(), action.clone());
    g.capture_cast_mana_action(p, &action);
    g.apply_legal(p, action).unwrap();
    assert!(!g.advance_replacements(true));
    assert!(!g.advance_entries());
    g.advance_mana_tap_bonus();
    g.finish_cast_mana_action();
}

#[track_caller]
pub(crate) fn choose(g: &mut Game, predicate: impl Fn(&Action) -> bool) {
    let a = g
        .legal_actions()
        .into_iter()
        .find(predicate)
        .unwrap_or_else(|| panic!("missing choice in {:?}", g.state.pending));
    act(g, a);
}

pub(crate) fn pay(g: &mut Game) {
    choose(g, |a| matches!(a, Action::PayCosts { .. }));
}

/// Resolve Null Summoner at threshold with only five untapped Islands left to pay.
pub(crate) fn threshold_linked_angel(game: &mut Game, p: Player) -> (CardId, Vec<CardId>) {
    let summoner = put(game, p, "Null Summoner", Zone::Hand);
    let angel = put(game, p.other(), "Serra Angel", Zone::Hand);
    let lands = (0..5)
        .map(|_| put(game, p, "Island", Zone::Battlefield))
        .collect();
    for _ in 0..7 {
        put(game, p, "Forest", Zone::Graveyard);
    }
    game.state.players[p.index()].mana = [0, 1, 1, 0, 0, 2];
    cast(game, summoner, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    act(
        game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    let object = Some(game.object_ref(angel));
    for _ in 0..8 {
        if matches!(game.state.pending, Pending::HandCardChoice { .. }) {
            break;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::FinishTargets)
        });
    }
    act(game, Action::ChooseHandCard { object });
    settle(game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    (angel, lands)
}

pub(crate) fn announce_hand_disguise(game: &mut Game, card: CardId) -> ObjectRef {
    act(game, Action::AnnounceDisguise { card });
    let object = game
        .state
        .announcing
        .as_ref()
        .unwrap()
        .item
        .source
        .unwrap()
        .object;
    assert_ne!(object.card, card);
    object
}

pub(crate) fn cast(g: &mut Game, id: CardId, target: Option<Target>) {
    if let Some(action) = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a,Action::Cast{card,target:t,..}if *card==id&&*t==target))
    {
        act(g, action);
    } else {
        announce(g, id, &target.into_iter().collect::<Vec<_>>());
    }
}

pub(crate) fn announce(g: &mut Game, id: CardId, targets: &[Target]) {
    act(g, Action::AnnounceCast { card: id });
    for &target in targets {
        act(g, Action::ChooseTarget { target });
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}

pub(crate) fn settle(g: &mut Game) {
    for _ in 0..48 {
        if g.outcome().is_some()
            || (g.state.stack.is_empty()
                && g.state.resolving.is_none()
                && g.state.pending == Pending::Priority)
        {
            return;
        }
        assert_eq!(
            g.state.pending,
            Pending::Priority,
            "scenario needs an explicit choice"
        );
        act(g, Action::Pass);
    }
    panic!("48-action resolution budget exhausted");
}

/// Check an indexed suggestion with just enough work to list it. Return the
/// cutoff and prefix so fixtures can compare worlds with different hidden cards.
#[track_caller]
pub(crate) fn check_partial_menu(game: &Game, action: &Action) -> (usize, Vec<Action>) {
    let actor = game.actor().unwrap();
    let mut control = game.clone();
    act(&mut control, action.clone());

    let (mut low, mut high) = (0, 1 << 20);
    while low < high {
        let mid = (low + high) / 2;
        Game::limit_next_legality_check(mid);
        if game.legal_actions().contains(action) {
            high = mid;
        } else {
            low = mid + 1;
        }
    }
    Game::limit_next_legality_check(low);
    let menu = game.legal_action_space();
    assert!(menu.manual_actions);
    let index = menu.choices.iter().position(|a| a == action).unwrap();

    // Indexed lookup consumes the one-shot limit before it calls apply.
    // Exercise raw validation independently with the same allowance.
    let mut indexed = game.clone();
    let mut raw = game.clone();
    Game::limit_next_legality_check(low);
    let by_index = indexed.apply_index(actor, game.revision(), index);
    Game::limit_next_legality_check(low);
    let by_action = raw.apply(actor, action.clone());
    assert_eq!(
        (by_index, by_action),
        (Ok(()), Ok(())),
        "{action:?} at {low} units"
    );
    for branch in [indexed, raw] {
        assert_eq!(branch.snapshot(), control.snapshot());
        assert_eq!(branch.revision(), control.revision());
    }
    (low, menu.choices)
}

/// Membership work must not scale with the numeric position of a choice.
#[track_caller]
pub(crate) fn check_numeric_proposal(game: &Game, action: Action, expected: bool) {
    let mut visited = 0;
    let found = game.visit_unfiltered_actions(
        &std::cell::Cell::new(0),
        Some(&action),
        &mut false,
        &mut |candidate| {
            if candidate != Action::Concede {
                visited += 1;
            }
            action == candidate
        },
    );
    assert_eq!(found, expected, "{action:?}");
    assert_eq!(visited, usize::from(expected), "{action:?}");
}

#[track_caller]
pub(crate) fn reject(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let revision = g.revision();
    assert_eq!(
        g.apply(g.actor().unwrap(), action.clone()),
        Err(Error::IllegalAction),
        "unexpected action {action:?}"
    );
    assert_eq!(g.snapshot(), before);
    assert_eq!(g.revision(), revision);
}

pub(crate) fn stats(g: &Game, id: CardId) -> (i128, i128) {
    let s = g.stats(id);
    (s.power, s.toughness)
}
