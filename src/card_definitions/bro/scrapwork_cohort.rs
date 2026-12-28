pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(6973), 1)],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 2,
        colored: [1, 0, 0, 0, 0, 0],
    })],
    ..CardRules::EMPTY
};
