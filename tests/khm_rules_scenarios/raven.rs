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
