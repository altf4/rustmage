// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::EnsureJaceToken,
            Instruction::EmpowerJace(AmountValue::Stat(StatValue::Count(
                CountFilter::controlled(CREATURE_KIND),
            ))),
        ],
    }],
    ..CardRules::EMPTY
};
