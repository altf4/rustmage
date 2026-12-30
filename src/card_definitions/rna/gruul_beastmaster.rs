pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::RIOT,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::OTHER_CREATURE_YOU_CONTROL),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::SourcePower,
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
