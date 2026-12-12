use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const TURN_RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::UntapControlledPermanentsDuringOtherUntapSteps],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DrawDuringOtherDrawSteps],
        },
    ],
    ..CardRules::EMPTY
};
const HAND_RULE: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NoMaximumHandSize],
    }],
    ..CardRules::EMPTY
};
const FIXED_HAND: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaximumHandSize(3)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn off_turn_untap_is_simultaneous_and_stun_applies_once_across_emblems() {
    let emblem = Card::from_name("@emblem/neo-tezzeret").unwrap();
    let _rules = fixture_rules::activate(&[(emblem, &TURN_RULES)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let other_land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let stunned = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    for id in [land, other_land, stunned] {
        g.state.objects[id as usize].tapped = true;
    }
    g.create_emblem(p.other(), emblem);
    g.create_emblem(p.other(), emblem);
    g.add_counter(stunned, CounterKind::Stun, 1);
    assert!(!g.untap_active_player());
    for id in [land, other_land] {
        assert!(!g.object_view(id).tapped);
    }
    assert!(g.object_view(stunned).tapped);
    assert_eq!(g.counter_count(stunned, CounterKind::Stun), 0);
}

#[test]
fn off_turn_draws_wait_for_the_active_players_private_draw_decision() {
    let emblem = Card::from_name("@emblem/neo-tezzeret").unwrap();
    let _rules = fixture_rules::activate(&[(emblem, &TURN_RULES)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        for owner in [p, p.other(), p.other()] {
            g.create_emblem(owner, emblem);
        }
        put(&mut g, p, "Lorehold, the Historian", Zone::Battlefield);
        g.state.step = Step::Upkeep;
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.state.step, Step::Draw);
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(g.hand_count(p.other()), 0);
        assert!(g.observe(p).miracle.is_some());
        assert!(g.observe(p.other()).miracle.is_none());
        reject(&mut g, Action::Pass);
        let paused = g.snapshot();
        let index = g
            .legal_actions()
            .iter()
            .position(|a| *a == Action::DeclineMiracle)
            .unwrap();
        act(&mut g, Action::DeclineMiracle);
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(g.hand_count(p.other()), 2);
        assert_eq!(g.actor(), Some(p));
        let expected = g.snapshot();
        g.restore(&paused).unwrap();
        g.apply_index(p, g.revision(), index).unwrap();
        assert_eq!(g.snapshot(), expected);
    }
}

#[test]
fn an_emblem_participates_in_maximum_hand_size_timestamp_order() {
    let emblem = Card::from_name("@emblem/neo-tezzeret").unwrap();
    let fixture = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[(emblem, &HAND_RULE), (fixture, &FIXED_HAND)]);
    let p = Player::P1;
    let mut g = scenario(p);
    spawn(&mut g, p, fixture, Zone::Battlefield);
    g.create_emblem(p, emblem);
    assert_eq!(g.maximum_hand_size(p), None);
    let later = spawn(&mut g, p, fixture, Zone::Battlefield);
    assert_eq!(g.maximum_hand_size(p), Some(3));
    g.move_object(later, Zone::Hand);
    assert_eq!(g.maximum_hand_size(p), None);
    assert_eq!(g.maximum_hand_size(p.other()), Some(7));
}
