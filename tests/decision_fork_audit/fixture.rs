use super::*;
use std::time::Instant;

// Fixed freeform deals. The streams deal identical sets of physical IDs and
// ordered libraries, but do not share future chance. Nothing in a proposal is
// read from a live match.
const LIVE: u64 = 66_080;
const SAMPLE: u64 = 231_424;
const HAND: [[usize; 7]; 2] = [[1, 2, 4, 5, 6, 8, 11], [2, 3, 4, 6, 8, 9, 11]];
const TOP: [[usize; 5]; 2] = [[10, 9, 3, 0, 7], [1, 7, 5, 0, 10]];

pub(super) fn named(s: &str) -> Card {
    Card::from_name(s).unwrap_or_else(|| panic!("unknown card {s}"))
}

// One scoped helper starts on the battlefield and funds the scenario. Other
// cards retain their printed definitions unless a scenario specifies a fixture.
pub(super) const STARTER: &str = "Leyline of Hope";
const FUEL: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        opening_hand_battlefield: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([8; 6]))],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

pub(super) struct Deal {
    decks: [Vec<Card>; 2],
    outside: OutsideGameConfig,
    rules: Vec<(Card, &'static CardRules)>,
    companions: bool,
}

impl Deal {
    pub fn new(hand: &[&str]) -> Self {
        let mut setup = Self {
            decks: [vec![Card::Forest; 12], vec![Card::Island; 12]],
            outside: OutsideGameConfig {
                mode: OutsideGameMode::CasualCollection,
                pools: [vec![], vec![]],
            },
            rules: vec![(named(STARTER), &FUEL)],
            companions: false,
        };
        setup.decks[0][HAND[0][0]] = named(STARTER);
        assert!(hand.len() < 7);
        for (&slot, &card) in HAND[0][1..].iter().zip(hand) {
            setup.decks[0][slot] = named(card)
        }
        setup
    }
    pub fn other(mut self, hand: &[&str]) -> Self {
        assert!(hand.len() <= 7);
        for (slot, &card) in HAND[1].into_iter().zip(hand) {
            self.decks[1][slot] = named(card)
        }
        self
    }
    pub fn top(mut self, top: &[&str]) -> Self {
        assert!(top.len() <= 5);
        for (slot, &card) in TOP[0].into_iter().zip(top) {
            self.decks[0][slot] = named(card)
        }
        self
    }
    pub fn other_top(mut self, top: &[&str]) -> Self {
        assert!(top.len() <= 5);
        for (slot, &card) in TOP[1].into_iter().zip(top) {
            self.decks[1][slot] = named(card);
        }
        self
    }
    pub fn pool(mut self, pool: &[&str]) -> Self {
        self.outside.pools[0] = pool.iter().map(|c| named(c)).collect();
        self
    }
    pub fn rules(mut self, name: &str, rules: &'static CardRules) -> Self {
        self.rules.push((named(name), rules));
        self
    }
    pub fn companion(mut self, card: &str) -> Self {
        self.companions = true;
        self.pool(&[card])
    }
    pub fn seven(mut self) -> Self {
        for deck in &mut self.decks {
            deck.truncate(7)
        }
        self
    }
    fn game(&self, seed: u64, outside: OutsideGameConfig) -> SearchGame {
        let config = Config {
            decks: self.decks.clone(),
            seed,
            starting_player: P0,
            deck_rules: DeckRules::Freeform,
        };
        if self.companions {
            SearchGame::new_with_companions(config, outside)
        } else {
            SearchGame::new_with_outside(config, outside)
        }
        .unwrap()
    }
    fn proposal(&self, opponent_moves: Vec<Action>) -> Hypothesis {
        Hypothesis::new(self.decks.clone(), SAMPLE, opponent_moves)
            .with_outside(self.outside.clone())
    }
    pub fn begin(mut self, audit: &mut Audit) -> Trial<'_> {
        let rules = fixture_rules::activate(&self.rules);
        // Only the owner's inventory is authorized. Use one extra private
        // card of a different identity in each live opponent's collection.
        for pool in &mut self.outside.pools {
            pool.push(Card::Swamp)
        }
        let live = [P0, P1].map(|viewer| {
            let mut pool = self.outside.clone();
            *pool.pools[viewer.other().index()].last_mut().unwrap() = Card::Mountain;
            self.game(LIVE, pool)
        });
        let reference = self.game(SAMPLE, self.outside.clone());
        Trial {
            audit,
            setup: self,
            reference,
            live,
            actions: Default::default(),
            cursors: Default::default(),
            _rules: rules,
        }
    }
    pub fn start(self, audit: &mut Audit) -> Trial<'_> {
        let mut t = self.begin(audit);
        t.open();
        t.mana();
        t
    }
}

// A fork stores a stream switch at a suspended replacement. The independent
// reference already uses that exact stream. Verify the switch, then compare
// the entire rules checkpoint after normalizing only this replay metadata.
#[track_caller]
fn assert_reference(actual: &SearchGame, reference: &SearchGame) {
    let game = actual.game();
    // Every contributor prompt must have a selection for its advertised method.
    let valid = match game.state.pending {
        Pending::Convoke { .. } => game.convoke_choice().is_some(),
        Pending::Improvise { .. } => game.improvise_choice().is_some(),
        Pending::Delve { .. } => game.delve_choice().is_some(),
        Pending::Waterbend { .. } => game.waterbend_choice().is_some(),
        Pending::CreatureTapPayment { .. } => game.creature_tap_payment().is_some(),
        _ => true,
    };
    assert!(valid, "missing selection for {:?}", game.state.pending);
    if actual.snapshot() == reference.snapshot() {
        return;
    }
    let mut snapshot = actual.game().snapshot();
    let base = &mut snapshot
        .0
        .zone_rules
        .as_mut()
        .and_then(|z| z.choice.as_mut())
        .expect("replay diverged outside a suspended replacement")
        .base;
    let (at, change) = base.stream_changes.pop().expect("missing stream switch");
    assert!(at <= base.picks.len());
    assert!(change.final_root);
    assert_eq!(change.seed, reference.game().state.rng.0);
    assert!(snapshot == reference.game().snapshot());
    let actor = reference.game().actor().unwrap();
    let rev = reference.game().revision();
    assert_eq!(
        actual.search_position(actor, rev).unwrap(),
        reference.search_position(actor, rev).unwrap()
    );
}

pub(super) struct Trial<'a> {
    audit: &'a mut Audit,
    setup: Deal,
    reference: SearchGame,
    live: [SearchGame; 2],
    // Played in the independent reference only.
    actions: [Vec<Action>; 2],
    cursors: [Option<(SearchReplay, usize)>; 2],
    _rules: fixture_rules::Guard,
}

impl Trial<'_> {
    pub fn game(&self) -> &Game {
        self.reference.game()
    }
    /// Public samples can distinguish the two historical streams. The
    /// preceding dispatch already reconstructed the sampled successor.
    /// Continue from its public evidence, rebuilding both replay cursors.
    pub fn follow_public_sample(&mut self) {
        let p = self.game().actor().unwrap();
        let live = self.position();
        let sampled = self
            .reference
            .search_position(p, self.game().revision())
            .unwrap();
        assert_ne!(live, sampled);
        assert!(matches!(
            SearchGame::from_hypothesis(&live, self.proposal(p), self.game().state.rng.0),
            Err(ForkError::IncompatibleHistory { .. })
        ));
        self.live = std::array::from_fn(|_| self.reference.clone());
        self.cursors = Default::default();
    }
    pub(super) fn position(&self) -> SearchPosition {
        let p = self.game().actor().unwrap();
        self.live[p.index()]
            .search_position(p, self.game().revision())
            .unwrap()
    }
    pub fn kind(&self) -> K {
        self.game().decision_kind().expect("game ended")
    }
    fn proposal(&self, viewer: Player) -> Hypothesis {
        self.setup
            .proposal(self.actions[viewer.other().index()].clone())
    }
    pub fn id(&self, name: &str) -> CardId {
        self.game()
            .state
            .objects
            .iter()
            .enumerate()
            .filter(|(_, o)| o.card == named(name) && o.zone != Zone::Library)
            .min_by_key(|(_, o)| o.zone != Zone::Hand)
            .unwrap_or_else(|| panic!("{name} missing"))
            .0 as CardId
    }
    pub fn target(&self, name: &str) -> Target {
        Target::Card(self.id(name))
    }
    #[track_caller]
    pub fn act(&mut self, action: Action) {
        self.dispatch(action, true);
    }

    #[track_caller]
    pub fn act_raw(&mut self, action: Action) {
        self.dispatch(action, false);
    }

    #[track_caller]
    fn dispatch(&mut self, action: Action, require_index: bool) {
        let kind = self.kind();
        let p = self.game().actor().unwrap();
        let rev = self.game().revision();
        let menu = self.game().legal_actions();
        let index = menu.iter().position(|a| a == &action);
        assert_eq!(
            index.is_some(),
            require_index,
            "unexpected menu membership for {action:?} from {p:?} {kind:?} {:?}",
            &menu[..menu.len().min(20)]
        );
        assert_ne!(action, Action::Concede);
        let host = &self.live[p.index()];
        let before = host.snapshot();
        let seed = self.game().state.rng.0;
        let start = Instant::now();
        let root = host.search_position(p, rev).unwrap();
        let projection = start.elapsed();
        let proposal = self.proposal(p);
        let completed = start.elapsed();
        let world = SearchGame::from_hypothesis(&root, proposal, seed)
            .unwrap_or_else(|e| panic!("{p:?} {kind:?} {rev} {action:?} {e}"));
        let cold = start.elapsed();
        let opponent = &self.actions[p.other().index()];
        let cursor = &mut self.cursors[p.index()];
        if let Some((replay, used)) = cursor {
            replay.advance(&root, opponent[*used..].to_vec()).unwrap();
            *used = opponent.len();
        } else {
            let first = self.setup.proposal(opponent.clone());
            *cursor = Some((SearchReplay::new(&root, first).unwrap(), opponent.len()));
        }
        let updated = start.elapsed();
        let cached = cursor.as_ref().unwrap().0.fork(seed).unwrap();
        let forked = start.elapsed();
        assert!(
            cached.snapshot() == world.snapshot(),
            "cached and cold worlds disagree at {kind:?} {rev}"
        );
        drop(cached);
        assert_eq!(world.game().decision_kind(), Some(kind));
        assert_reference(&world, &self.reference);
        assert_eq!(world.search_position(p, rev).unwrap(), root);
        let snap = world.snapshot();
        let mut raw = world.clone();
        let mut sibling = world.clone();
        drop(world);
        assert_eq!(raw.apply(p.other(), action.clone()), Err(Error::WrongActor));
        assert_eq!(
            raw.apply_index(p, rev, menu.len()),
            Err(Error::IllegalAction)
        );
        assert!(raw.snapshot() == snap);
        let dispatch = Instant::now();
        raw.apply_at(&root, action.clone()).unwrap();
        let dispatched = dispatch.elapsed();
        assert!(sibling.snapshot() == snap);
        if let Some(other) = menu
            .iter()
            .find(|a| **a != action && **a != Action::Concede)
        {
            sibling.apply(p, other.clone()).unwrap();
        } else {
            self.audit.forced += 1;
            if let Some(index) = index {
                sibling.apply_index(p, rev, index).unwrap();
            } else {
                sibling.apply(p, action.clone()).unwrap();
            }
            assert!(sibling.snapshot() == raw.snapshot());
        }
        sibling.restore(&snap).unwrap();
        assert_eq!(
            sibling.apply_at(&root, action.clone()),
            Err(Error::StaleRevision)
        );
        assert!(sibling.snapshot() == snap);
        if let Some(index) = index {
            assert_eq!(
                sibling.apply_index(p, rev, index),
                Err(Error::StaleRevision)
            );
            sibling
                .apply_index(p, sibling.game().revision(), index)
                .unwrap();
        } else {
            sibling.apply(p, action.clone()).unwrap();
        }
        self.reference.apply(p, action.clone()).unwrap();
        self.actions[p.index()].push(action.clone());
        assert!(
            sibling.snapshot() == raw.snapshot(),
            "dispatch diverged at {kind:?} {rev} {action:?}"
        );
        assert_reference(&raw, &self.reference);
        if let Some(next) = raw.game().actor() {
            let child = raw.search_position(next, raw.game().revision()).unwrap();
            let next_seed = self.game().state.rng.0;
            let continued =
                SearchGame::from_hypothesis(&child, self.proposal(next), next_seed).unwrap();
            assert_reference(&continued, &self.reference);
        }
        assert!(host.snapshot() == before);
        assert_eq!(host.game().revision(), rev);
        for host in &mut self.live {
            host.apply(p, action.clone()).unwrap()
        }
        self.audit.actors[p.index()] += 1;
        *self.audit.visits.entry(kind).or_default() += 1;
        if self.audit.timings {
            eprintln!(
                "fork-timing {}",
                serde_json::json!({
                    "kind":kind, "actor":p, "revision":rev,
                    "projection_ns":projection.as_nanos(),
                    "completion_ns":(completed-projection).as_nanos(),
                    "cold_ns":(cold-completed).as_nanos(),
                    "advance_ns":(updated-cold).as_nanos(),
                    "fork_ns":(forked-updated).as_nanos(),
                    "dispatch_ns":dispatched.as_nanos(),
                    "state_bytes":raw.game().state_bytes(),
                    "view_bytes":raw.recorded_view_bytes(),
                })
            );
        }
    }

    #[track_caller]
    pub fn pick(&mut self, predicate: impl Fn(&Action) -> bool) {
        let choices = self.game().legal_actions();
        let action = choices.iter().find(|a| predicate(a)).unwrap_or_else(|| {
            panic!(
                "no match for {:?} {:?}",
                self.kind(),
                &choices[..choices.len().min(32)]
            )
        });
        self.act(action.clone());
    }
    pub fn open(&mut self) {
        self.main_phase(1);
    }

    pub fn main_phase(&mut self, turn: u32) {
        self.advance(|t| {
            t.kind() == K::Priority
                && t.game().state.turn == turn
                && t.game().state.step == Step::Main1
        });
    }
    pub fn mana(&mut self) {
        let fuel = self.id(STARTER);
        self.pick(|a| matches!(a, Action::ActivateMana { card, .. } if *card == fuel));
    }
    pub fn cast(&mut self, name: &str, target: Option<Target>) {
        let id = self.id(name);
        if let Some(a) = self.game().legal_actions().into_iter().find(
            |a| matches!(a, Action::Cast { card, target: t, .. } if *card == id && *t == target),
        ) {
            self.act(a);
        } else {
            self.announce(name);
            if let Some(target) = target {
                self.act(Action::ChooseTarget { target })
            }
            if self.game().legal_actions().contains(&Action::FinishTargets) {
                self.act(Action::FinishTargets)
            }
            self.pay();
        }
    }
    pub fn announce(&mut self, name: &str) {
        let card = self.id(name);
        self.act(Action::AnnounceCast { card });
    }
    pub fn pay(&mut self) {
        self.pick(|a| matches!(a, Action::PayCosts { .. }))
    }
    pub fn resolve(&mut self, name: &str) {
        self.cast(name, None);
        self.pass();
    }
    pub fn pass(&mut self) {
        self.act(Action::Pass);
        self.act(Action::Pass);
    }
    #[track_caller]
    pub fn first(&mut self, kind: K) {
        assert_eq!(self.kind(), kind);
        self.pick(|a| *a != Action::Concede)
    }

    #[track_caller]
    pub fn until(&mut self, kind: K) {
        self.advance(|t| t.kind() == kind);
    }

    #[track_caller]
    fn advance(&mut self, reached: impl Fn(&Self) -> bool) {
        for _ in 0..80 {
            if reached(self) {
                return;
            }
            match self.kind() {
                K::Mulligan => self.act(Action::Keep),
                K::OpeningHand => {
                    let action = self
                        .game()
                        .legal_actions()
                        .into_iter()
                        .find(|a| matches!(a, Action::BeginOnBattlefield { .. }))
                        .unwrap_or(Action::FinishOpeningHand);
                    self.act(action);
                }
                K::Priority => self.act(Action::Pass),
                K::Attackers => self.act(Action::FinishAttackers),
                K::Blockers => self.act(Action::FinishBlockers),
                kind @ (K::OrderTriggers | K::Discard) => self.first(kind),
                other => panic!("unexpected {other:?} while advancing"),
            }
        }
        panic!("did not reach the expected decision")
    }

    // Some scalar and allocation domains have more legal values than the
    // indexed representatives. Try one such action and a nearby invalid one.
    #[track_caller]
    pub fn raw(&self, action: Action, invalid: Action) {
        let actor = self.game().actor().unwrap();
        let host = &self.live[actor.index()];
        let before = host.snapshot();
        let root = host.search_position(actor, self.game().revision()).unwrap();
        let mut branch =
            SearchGame::from_hypothesis(&root, self.proposal(actor), self.game().state.rng.0)
                .unwrap();
        let saved = branch.snapshot();
        assert!(!branch.game().legal_actions().contains(&action));
        let field = match action {
            Action::ChooseMana { .. } if self.game().mana_combination_choice().is_some() => {
                "mana_combination"
            }
            Action::ChooseMana { .. } => "mana_split",
            Action::ChooseX { .. } => "x_choice",
            Action::PayCosts { .. } => "mana_payment",
            Action::ChooseManaLotSpend { .. } => "mana_lot_spend",
            Action::ChooseCounterRemoval { .. } => "counter_removal",
            Action::ChoosePlayerCounterRemoval { .. } => "player_counter_removal",
            Action::AssignDamage { .. } => "damage_assignment",
            Action::ChooseSourceCounterAmount { .. } => "source_counter_choice",
            Action::ChoosePlayerCounterAmount { .. } => "player_counter_choice",
            Action::AllocateTargetAmount { .. } => "target_amount",
            _ => panic!("missing numeric domain check for {action:?}"),
        };
        let evidence: serde_json::Value =
            serde_json::from_slice(root.current().legal_action_space().unwrap()).unwrap();
        assert!(
            !evidence[field].is_null(),
            "missing {field} in legal action space"
        );
        assert_eq!(branch.apply_at(&root, invalid), Err(Error::IllegalAction));
        assert!(branch.snapshot() == saved);
        let mut expected = self.reference.clone();
        expected.apply(actor, action.clone()).unwrap();
        branch.apply_at(&root, action.clone()).unwrap();
        assert!(branch.snapshot() == expected.snapshot());
        if let Some(next) = branch.game().actor() {
            let child = branch
                .search_position(next, branch.game().revision())
                .unwrap();
            let mut moves = self.actions[next.other().index()].clone();
            if actor != next {
                moves.push(action);
            }
            let replayed = SearchGame::from_hypothesis(
                &child,
                self.setup.proposal(moves),
                expected.game().state.rng.0,
            )
            .unwrap();
            assert_reference(&replayed, &expected);
        }
        assert!(host.snapshot() == before);
    }
    pub fn reject(&self, action: Action) {
        let p = self.game().actor().unwrap();
        let host = &self.live[p.index()];
        let root = host.search_position(p, self.game().revision()).unwrap();
        let mut branch =
            SearchGame::from_hypothesis(&root, self.proposal(p), self.game().state.rng.0).unwrap();
        assert!(!branch.game().legal_actions().contains(&action));
        let saved = branch.snapshot();
        assert_eq!(branch.apply_at(&root, action), Err(Error::IllegalAction));
        assert!(branch.snapshot() == saved);
    }
    pub fn land(&mut self, name: &str) {
        self.act(Action::PlayLand {
            card: self.id(name),
        });
    }
    pub fn target_card(&mut self, name: &str) {
        self.act(Action::ChooseTarget {
            target: self.target(name),
        });
    }
    pub fn activate(&mut self, name: &str, ability: u16) {
        let id = self.id(name);
        self.pick(|a| matches!(a, Action::Activate { card, ability: i, .. } if id == *card && ability == *i));
    }
    pub fn announce_ability(&mut self, name: &str, ability: u16) {
        self.act(Action::AnnounceActivate {
            card: self.id(name),
            ability,
            counter_payment: Counters::default(),
        })
    }

    #[track_caller]
    pub fn finish_payment(&mut self) {
        for _ in 0..24 {
            if self.game().state.announcing.is_none() {
                return;
            }
            self.pick(|a| {
                matches!(
                    a,
                    Action::BeginOrderedCosts
                        | Action::ChooseCastCost { .. }
                        | Action::ChooseSpellCost { .. }
                        | Action::PayCosts { .. }
                        | Action::PaySneakReturn { .. }
                        | Action::PayWebSlingingReturn { .. }
                        | Action::PayBeamMeUpReturn { .. }
                        | Action::PayCasualty { .. }
                        | Action::PayBlight { .. }
                        | Action::PayConspire { .. }
                        | Action::ChooseTeammate { .. }
                        | Action::FinishTeamwork
                        | Action::ChooseBeholdCost { .. }
                        | Action::ChooseAdditionalCost { .. }
                        | Action::FinishTargets
                )
            });
        }
        panic!("ordered payment did not finish");
    }
}

// Typed spells for rule paths that do not need a particular printed card.
pub(super) const fn spell(program: &'static [Instruction]) -> CardRules {
    CardRules {
        effect: Effect::Spell(TargetPlan::NONE, program),
        ..CardRules::EMPTY
    }
}
pub(super) const fn opener(power: i32, toughness: i32) -> CardRules {
    CardRules {
        effect: Effect::Creature(power, toughness),
        extras: &CardExtras {
            opening_hand_battlefield: true,
            ..CardExtras::EMPTY
        },
        keywords: Keywords::HASTE,
        ..CardRules::EMPTY
    }
}

pub(super) const fn ability(program: &'static [Instruction]) -> ActivatedAbility {
    ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program,
        sorcery: false,
        once_per_turn: false,
    }
}
pub(super) const fn on_creature(program: &'static [Instruction]) -> CardRules {
    CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            program,
        ),
        ..CardRules::EMPTY
    }
}
