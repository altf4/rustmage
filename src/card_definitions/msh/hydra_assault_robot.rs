pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::KindOrSubtype {
            kinds: ARTIFACT_KIND,
            subtype: "Villain",
        }),
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::damage(1)],
    }],
    ..CardRules::EMPTY
};
