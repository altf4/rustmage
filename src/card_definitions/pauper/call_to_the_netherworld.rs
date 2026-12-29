pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            predicate: &TargetPredicate::Colors(4),
        }),
        &[Instruction::RETURN_TO_HAND],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Madness,
        targets: TargetPlan::NONE,
        program: &[Instruction::OfferMadnessCast(ManaCost {
            colored: [0, 0, 0, 0, 0, 0],
            generic: 0,
        })],
    }],
    ..CardRules::EMPTY
};
