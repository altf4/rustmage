pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DuringOpponentsTurn(
            &TriggerCondition::PlayerAttacksWithAtLeast(2),
        ),
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitBlocksThisCombat(Subject::Source)],
    }],
    ..CardRules::EMPTY
};
