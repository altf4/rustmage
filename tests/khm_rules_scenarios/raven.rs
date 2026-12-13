//! Source-independent combat cohorts and private outside-game choices.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const WATCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::ControlledCreatureCombatDamagePlayerCohort(Keywords::FLYING),
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::LookEventPlayerHand,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};
const DOUBLE_FLIER: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE.union(Keywords::FLYING),
    ..CardRules::EMPTY
};
const GRANT_FLIGHT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::FLYING,
        }],
    ),
    ..CardRules::EMPTY
};

fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..120 {
        if done(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("expected Kaldheim choice or combat step");
}
fn both(g: &mut Game, action: Action) {
    let saved = g.snapshot();
    let mut indexed = g.clone();
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    indexed
        .apply_index(actor, indexed.revision(), index)
        .unwrap();
    act(g, action.clone());
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), g.snapshot());
}
fn start_watch(g: &mut Game, player: Player, name: &str) {
    if g.actor() != Some(player) {
        act(g, Action::Pass);
    }
    let spell = put(g, player, name, Zone::Hand);
    cast(g, spell, None);
    settle(g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}
fn inspect(g: &mut Game, watcher: Player, secret: CardId) {
    advance(g, |g| {
        matches!(g.state.pending, Pending::HandCardChoice { .. })
    });
    let view = g.observe(watcher).hand_choice.unwrap();
    assert_eq!(view.actor, watcher);
    assert_eq!(view.victim, Some(watcher.other()));
    assert!(view.inspected_cards.unwrap().iter().any(|o| o.id == secret));
    assert!(g.observe(watcher.other()).hand_choice.is_none());
    let object = g.object_ref(secret);
    reject(
        g,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    both(g, Action::ChooseHandCard { object: None });
}

#[test]
fn simultaneous_fliers_make_one_look_and_draw_in_each_damage_step_after_the_source_left() {
    let _rules =
        fixture_rules::activate(&[(Card::Divination, &WATCH), (Card::HillGiant, &DOUBLE_FLIER)]);
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let double = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let single = put(&mut g, p, "Spectral Sailor", Zone::Battlefield);
    let ground = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let secret = put(&mut g, q, "Lightning Strike", Zone::Hand);
    let second_draw = put(&mut g, p, "Island", Zone::Library);
    let first_draw = put(&mut g, p, "Mountain", Zone::Library);
    start_watch(&mut g, p, "Divination");
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [double, single, ground] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    inspect(&mut g, p, secret);
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.object_view(first_draw).zone, Zone::Hand);
    assert_eq!(g.object_view(second_draw).zone, Zone::Library);
    inspect(&mut g, p, secret);
    assert_eq!(g.state.step, Step::CombatDamage);
    assert_eq!(g.object_view(second_draw).zone, Zone::Hand);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[q.index()].life, 15);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.object_view(secret).zone, Zone::Hand);
}

#[test]
fn flying_is_checked_at_damage_and_only_the_controller_who_deals_player_damage_triggers() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &WATCH),
        (opt, &WATCH),
        (Card::GiantGrowth, &GRANT_FLIGHT),
    ]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let ground = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let airborne = put(&mut g, p, "Spectral Sailor", Zone::Battlefield);
    let enemy = put(&mut g, q, "Spectral Sailor", Zone::Battlefield);
    let walker = put(&mut g, q, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.state.objects[walker as usize].counters.loyalty = 4;
    let secret = put(&mut g, q, "Shock", Zone::Hand);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    let flight = put(&mut g, p, "Giant Growth", Zone::Hand);
    start_watch(&mut g, p, "Divination");
    start_watch(&mut g, q, "Opt");
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    let defender = g.object_ref(walker);
    act(
        &mut g,
        Action::AttackPlaneswalker {
            card: airborne,
            defender,
        },
    );
    act(&mut g, Action::Attack { card: ground });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::FinishBlockers);
    let mut without = g.clone();
    advance(&mut without, |g| g.state.step == Step::Main2);
    assert_eq!(without.object_view(walker).counters.loyalty, 3);
    assert_eq!(without.state.players[q.index()].life, 18);
    assert_eq!(without.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(without.state.players[q.index()].cards_drawn_this_turn, 0);

    act(&mut g, Action::TapMana { card: forest });
    cast(&mut g, flight, Some(Target::Card(ground)));
    inspect(&mut g, p, secret);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(g.state.players[q.index()].cards_drawn_this_turn, 0);
    advance(&mut g, |g| {
        g.state.active == q && g.state.pending == Pending::Attackers
    });
    act(&mut g, Action::Attack { card: enemy });
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[p.index()].life, 19);
    assert_eq!(g.state.players[q.index()].cards_drawn_this_turn, 1);
}

const OUTSIDE_TOP: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ChooseOutsideCardToLibraryTop],
    ),
    ..CardRules::EMPTY
};
const DRAW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};

fn outside_game(p: Player, mode: OutsideGameMode, own: Vec<Card>, opponent: Vec<Card>) -> Game {
    let mut pools = [Vec::new(), Vec::new()];
    pools[p.index()] = own;
    pools[p.other().index()] = opponent;
    let configured = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 40], vec![Card::Island; 40]],
            seed: 47227,
            starting_player: p,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig { mode, pools },
    )
    .unwrap();
    let mut g = scenario(p);
    g.state.outside_game = configured.state.outside_game;
    g
}
fn offer_outside(g: &mut Game, p: Player) {
    let spell = put(g, p, "Divination", Zone::Hand);
    cast(g, spell, None);
    advance(g, |g| {
        matches!(g.state.pending, Pending::OutsideGameChoice { .. })
    });
}

#[test]
fn a_private_outside_card_displaces_a_known_top_and_is_drawn_normally() {
    let opt = Card::from_name("Opt").unwrap();
    let angel = Card::from_name("Serra Angel").unwrap();
    let _rules = fixture_rules::activate(&[(Card::Divination, &OUTSIDE_TOP), (opt, &DRAW)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let own = vec![angel, Card::Mountain];
        let mut g = outside_game(
            p,
            OutsideGameMode::CasualCollection,
            own.clone(),
            vec![Card::Island, Card::Plains, Card::Swamp],
        );
        let previous = put(&mut g, p, "Shivan Dragon", Zone::Library);
        g.remember_library_top(p, g.object_ref(previous));
        let exiled = put(&mut g, p, "Grizzly Bears", Zone::Exile);
        offer_outside(&mut g, p);
        assert_eq!(g.observe(p).outside_choice.unwrap().pool, Some(own.clone()));
        assert!(g.observe(q).outside_choice.unwrap().pool.is_none());
        assert_eq!(
            g.observe(q).known_library_top[p.index()].unwrap().object,
            g.object_ref(previous)
        );
        reject(&mut g, Action::ChooseOutsideCard { index: 2 });
        reject(&mut g, Action::ChooseOutsideBasic { card: Card::Forest });
        let mut declined = g.clone();
        both(&mut declined, Action::DeclineOutsideCards);
        assert_eq!(
            declined.observe(q).known_library_top[p.index()]
                .unwrap()
                .object,
            declined.object_ref(previous)
        );
        assert_eq!(
            declined.observe(p).owned_outside.unwrap()[p.index()],
            Some(own)
        );

        let before = g.state.objects.len();
        both(&mut g, Action::ChooseOutsideCard { index: 1 });
        assert_eq!(g.state.objects.len(), before + 1);
        let top = g.observe(p).known_library_top[p.index()].unwrap();
        assert_eq!(top.card, Card::Mountain);
        assert_eq!(g.object_view(top.object.card).zone, Zone::Library);
        assert_eq!(
            g.observe(p).owned_outside.unwrap()[p.index()],
            Some(vec![angel])
        );
        assert!(g.observe(q).known_library_top[p.index()].is_none());
        assert!(g.observe(q).zone_reveals.is_empty());
        assert!(
            !g.observe(q)
                .objects
                .iter()
                .any(|object| object.id == top.object.card)
        );
        assert_eq!(g.object_view(exiled).zone, Zone::Exile);
        let spell = put(&mut g, p, "Opt", Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(g.object_view(top.object.card).zone, Zone::Hand);
        assert_eq!(g.state.players[p.index()].library.last(), Some(&previous));
        assert!(
            !g.observe(q)
                .known_hand
                .contains(&g.object_ref(top.object.card))
        );
    }
}

#[test]
fn empty_collections_allow_a_private_decline_and_limited_can_choose_an_unrestricted_basic() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &OUTSIDE_TOP)]);
    let angel = Card::from_name("Serra Angel").unwrap();
    let p = Player::P0;
    for mode in [
        OutsideGameMode::CasualCollection,
        OutsideGameMode::LimitedSideboard,
    ] {
        let mut g = outside_game(p, mode, vec![], vec![angel]);
        offer_outside(&mut g, p);
        assert!(g.observe(p.other()).outside_choice.unwrap().pool.is_none());
        reject(&mut g, Action::ChooseOutsideCard { index: 0 });
        if mode == OutsideGameMode::LimitedSideboard {
            both(&mut g, Action::ChooseOutsideBasic { card: Card::Island });
            assert_eq!(
                g.observe(p).known_library_top[p.index()].unwrap().card,
                Card::Island
            );
            assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
        } else {
            reject(&mut g, Action::ChooseOutsideBasic { card: Card::Island });
            let count = g.state.objects.len();
            both(&mut g, Action::DeclineOutsideCards);
            assert_eq!(g.state.objects.len(), count);
        }
    }
}
