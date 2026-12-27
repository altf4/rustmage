pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ProhibitBlocksWithKeywordsThisTurn(
            Keywords::DEFENDER,
        )],
    }],
    ..CardRules::EMPTY
};
