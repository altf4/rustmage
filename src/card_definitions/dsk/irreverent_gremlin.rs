pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::CreaturePowerAtMost(2)),
        &[
            Instruction::IfOptionalAbilityUnused { skip: 3 },
            Instruction::may_pay(
                &[ResolutionCost {
                    objects: Some(ResolutionObjectCost {
                        cost: AdditionalCost::DISCARD,
                        count: 1,
                    }),
                    ..ResolutionCost::FREE
                }],
                2,
            ),
            Instruction::RecordOncePerTurn,
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
