pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(32)), &[Instruction::Destroy]),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Madness,
        targets: TargetPlan::NONE,
        program: &[Instruction::OfferMadnessCast(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 0,
        })],
    }],
    ..CardRules::EMPTY
};
