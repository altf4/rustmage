//! The whole count contributes, and only during its controller's turn after the threshold.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};
const BONUS: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: StatValue::OwnTurnCountAtLeast {
        filter: CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 2,
            exclude: 0,
            subtype: Some("Mountain"),
            basic: false,
            other: false,
            cards_only: false,
        },
        minimum: 4,
    },
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(0, BONUS)],
}];
const SOURCE: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        scaling_modifiers: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn changing_mountain_count_controller_and_active_player_immediately_updates_the_full_bonus() {
    let _scope = fixture_rules::activate(&[(Card::HillGiant, &SOURCE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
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
