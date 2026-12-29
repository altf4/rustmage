// Oracle and official release notes: sample distinct controlled land names once at resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileOpponentTopChooseLandPlayWhileExiled(
            AmountValue::Stat(StatValue::DistinctNames(CountFilter::controlled(LAND_KIND))),
        )],
    }],
    ..CardRules::EMPTY
};
