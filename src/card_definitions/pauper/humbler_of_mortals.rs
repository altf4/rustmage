pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EnchantmentEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantControlledCreaturesThisTurn(
            Keywords::TRAMPLE,
        )],
    }],
    ..CardRules::EMPTY
};
