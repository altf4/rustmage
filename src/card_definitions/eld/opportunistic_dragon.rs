pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::opposing_permanent(0),
                predicate: &TargetPredicate::Subtype("Human"),
            },
            TargetRule::opposing_permanent(ARTIFACT_KIND),
        ])),
        program: &[Instruction::GainControlWithoutAbilitiesOrCombatUntilSourceLeaves],
    }],
    ..CardRules::EMPTY
};
