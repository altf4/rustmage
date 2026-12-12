pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksOrBlocks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrowScaled {
            subject: Subject::Source,
            amount: AmountValue::GreatestCreaturePowerOrToughness(CreatureFilter {
                relation: 0,
                other: true,
                subtype: None,
                keyword: Keywords::NONE,
                attacking: false,
                tokens: None,
                artifact: false,
            }),
            power: 1,
            toughness: 1,
        }],
    }],
    ..CardRules::EMPTY
};
