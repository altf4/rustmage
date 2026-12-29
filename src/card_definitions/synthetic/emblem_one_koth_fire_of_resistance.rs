pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::Permanent {
            kinds: LAND_KIND,
            subtypes: &["Mountain"],
            tokens: None,
        }),
        targets: one(TargetRule::Any),
        program: &[Instruction::damage(4)],
    }],
    ..CardRules::EMPTY
};
