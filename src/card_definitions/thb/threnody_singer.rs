pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(StatValue::Devotion(ChoiceColor::Blue)),
            power: -1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
