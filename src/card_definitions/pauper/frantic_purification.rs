pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::ENCHANTMENT), &[Instruction::DESTROY]),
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
