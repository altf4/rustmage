pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Object(ObjectTarget {
                nonland: true,
                ..ObjectTarget::YOUR_GRAVEYARD
            }),
            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
