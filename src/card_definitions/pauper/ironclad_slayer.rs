pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Aura"),
            },
            TargetRule::Filtered {
                base: &TargetRule::in_your_graveyard(0),
                predicate: &TargetPredicate::Subtype("Equipment"),
            },
        ])),
        program: &[Instruction::may(1), Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
