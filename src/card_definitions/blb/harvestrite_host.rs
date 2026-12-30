pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::enters_you(EntryPredicate::SourceOr(
            &EntryPredicate::subtypes(&["Rabbit"]),
        )),
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
