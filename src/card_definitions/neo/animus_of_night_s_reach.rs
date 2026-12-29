pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::NONE,
        program: &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::EventPlayerStat(StatValue::Count(CountFilter::in_your_graveyard(
                1,
            ))),
            power: 1,
            toughness: 0,
        }],
    }],
    ..CardRules::EMPTY
};
