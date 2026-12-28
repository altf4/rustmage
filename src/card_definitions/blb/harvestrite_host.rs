pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::SourceOrSubtypeAny(&[
            "Rabbit",
        ])),
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::creature_you_control())),
        program: &[
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::IfThisAbilityResolutionNumber { number: 2, skip: 1 },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
