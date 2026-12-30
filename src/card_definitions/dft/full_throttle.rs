// Complete Oracle/XMage: two main-relative combats and a repeated source-independent delay.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::AdditionalCombatsAfterCurrentMain(2),
            Instruction::ScheduleBeginCombatThisTurn { ability: 0 },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        &[Instruction::UntapCreaturesThatAttackedThisTurn],
    )],
    ..CardRules::EMPTY
};
