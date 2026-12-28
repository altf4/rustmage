// Direct typed behavior from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::TokensEnterYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::May { skip: 1 }, Instruction::draw(1)],
    }],
    ..CardRules::EMPTY
};
