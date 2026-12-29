pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::in_your_graveyard(1)),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
