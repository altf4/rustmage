pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::EquippedCreaturesYouControl,
                power: 1,
                toughness: 1,
            },
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::SourcePower,
                minimum: 4,
                skip: 1,
            },
            Instruction::draw(1),
        ],
    }],
    ..CardRules::EMPTY
};
