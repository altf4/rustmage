const REV_BONUS: ScalingModifier =
    ScalingModifier::attached_creature(StatValue::SourceCounters(CounterKind::Rev), 1, 0);
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(REV_BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::damage(3)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDepartureBatch(DepartureRule::CREATURE_DIES),
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::Rev,
                1,
            )],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
