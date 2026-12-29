// Complete typed behavior from the pinned Oracle and XMage implementation.
const fn hexproof_on_your_turn(subtype: &'static str) -> KeywordGrant {
    KeywordGrant::matching(
        CreatureFilter {
            subtype: Some(subtype),
            ..CreatureFilter::YOURS
        },
        Keywords::HEXPROOF,
    )
    .during_your_turn()
}
const MOUNTS: KeywordGrant = hexproof_on_your_turn("Mount");
const VEHICLES: KeywordGrant = hexproof_on_your_turn("Vehicle");

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledSubtypeAttacksAny(&["Mount", "Vehicle"]),
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Entering,
            CounterKind::PlusOne,
            1,
        )],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(MOUNTS),
            StaticAbilityFragment::KeywordGrant(VEHICLES),
        ],
    }],
    ..CardRules::EMPTY
};
