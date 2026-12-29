const CHARGE_BONUS: ScalingModifier =
    ScalingModifier::attached_creature(StatValue::SourceCounters(CounterKind::Charge), 1, 1);
const STATIC: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(CHARGE_BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: STATIC,
    ..CardRules::EMPTY
};
