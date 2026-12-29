use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FRONT: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::damage_players(PlayerSet::Controller, 2),
            Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Link,
            },
            Instruction::GrantExiled(ExileGrant::play(ExileWindow::ThisTurn)),
        ],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayCardExiledWithSource,
        targets: TargetPlan::NONE,
        program: &[Instruction::TransformSource],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const BACK: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    ..CardRules::EMPTY
};
fn fixture() -> (fixture_rules::Guard, Card, Card) {
    let front = Card::from_name("Blightreaper Thallid").unwrap();
    let back = Card::from_name("Blightsower Thallid").unwrap();
    (
        fixture_rules::activate(&[(front, &FRONT), (back, &BACK)]),
        front,
        back,
    )
}
fn exile_top(g: &mut Game, source: CardId, top: Card) -> CardId {
    let p = g.state.active;
    let id = spawn(g, p, top, Zone::Library);
    let life = g.state.players[p.index()].life;
    act(
        g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(g);
    settle(g);
    assert_eq!(g.object_view(id).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, life - 2);
    id
}
#[test]
fn lands_and_committed_spells_trigger_only_the_linked_incarnation_even_with_an_independent_permission()
 {
    let (_rules, front, back) = fixture();
    let p = Player::P0;
    for top in [Card::Forest, Card::GrizzlyBears] {
        let mut g = scenario(p);
        let one = spawn(&mut g, p, front, Zone::Battlefield);
        let other = spawn(&mut g, p, front, Zone::Battlefield);
        let played = exile_top(&mut g, one, top);
        let unrelated = exile_top(&mut g, other, Card::Forest);
        let saved = g.snapshot();
        g.state.turn += 1;
        let action = if top.is_land() {
            Action::PlayLand { card: played }
        } else {
            Action::AnnounceExile { card: played }
        };
        reject(&mut g, action.clone());
        let object = g.object_ref(played);
        g.grant_exile_play_permission(p, object, false);
        act(&mut g, action.clone());
        if !top.is_land() {
            assert_eq!(g.object_view(one).card, front);
            assert!(g.state.pending_triggers.is_empty());
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.object_view(one).card, back);
        assert_eq!(g.object_view(other).card, front);
        assert!(g.on_battlefield(played));
        assert_eq!(g.object_view(unrelated).zone, Zone::Exile);
        g.restore(&saved).unwrap();
        g.move_object(played, Zone::Hand);
        g.move_object(played, Zone::Exile);
        let replacement = g.object_ref(played);
        assert_ne!(object, replacement);
        g.grant_exile_play_permission(p, replacement, false);
        act(&mut g, action);
        if !top.is_land() {
            pay(&mut g);
        }
        settle(&mut g);
        assert_eq!(g.object_view(one).card, front);
        assert_eq!(g.object_view(other).card, front);
    }
}

#[test]
fn proposals_rollback_and_commit_rechecks_the_live_observer_after_costs() {
    let (_rules, front, back) = fixture();
    let p = Player::P1;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, front, Zone::Battlefield);
    let played = exile_top(&mut g, source, Card::GrizzlyBears);
    // An opponent-owned linked return makes a failed proposal reversible.
    let blocker = put(&mut g, p, "Banishing Light", Zone::Battlefield);
    let prisoner = put(&mut g, p.other(), "Bear Cub", Zone::Exile);
    g.state.exile_links.push(ExileLink {
        source: g.object_ref(blocker),
        exiled: g.object_ref(prisoner),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });
    let original = g.object_ref(played);
    let source_ref = g.object_ref(source);
    let saved = g.snapshot();
    let action = Action::AnnounceExile { card: played };
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut indexed = g.clone();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut g, action.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    assert!(g.state.cast_rollback.is_some());
    let proposed = g.snapshot();
    g.finish_cast_rollback(false);
    assert_eq!(g.snapshot(), saved);
    assert_eq!(g.object_ref(played), original);
    assert!(
        g.observe(p)
            .linked_exile
            .iter()
            .any(|row| row.source == source_ref && row.exiled == original)
    );
    g.restore(&proposed).unwrap();
    g.move_object(source, Zone::Hand);
    g.move_object(source, Zone::Battlefield);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(source).card, front);
    let mut stolen = indexed.clone();
    stolen.record_control(source_ref, p.other(), None);
    pay(&mut stolen);
    settle(&mut stolen);
    assert_eq!(stolen.object_view(source).card, front);
    pay(&mut indexed);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(source).card, back);
}
#[test]
fn another_acquisition_or_unrelated_exile_does_not_supply_a_printed_play_trigger() {
    let (_rules, front, _) = fixture();
    let p = Player::P0;
    for (origin, cohort) in [(None, Some(17)), (Some(27), None)] {
        let mut g = scenario(p);
        let id = spawn(&mut g, p, front, Zone::Battlefield);
        let unrelated = spawn(&mut g, p, Card::Forest, Zone::Exile);
        let source = g.object_ref(id);
        let old = g.object_ref(unrelated);
        g.link_exile_with_cohort(source, origin, cohort, old);
        let new = exile_top(&mut g, id, Card::GrizzlyBears);
        assert!(
            g.observe(p)
                .exile_permissions
                .iter()
                .all(|row| row.object.card == new)
        );
        reject(&mut g, Action::PlayLand { card: unrelated });
        g.grant_exile_play_permission(p, old, false);
        act(&mut g, Action::PlayLand { card: unrelated });
        settle(&mut g);
        assert_eq!(g.object_view(id).card, front);
    }
}
