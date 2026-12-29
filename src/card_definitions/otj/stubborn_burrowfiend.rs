pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfSaddledFirst,
        &[
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    CREATURE_KIND,
                ))),
                power: 1,
                toughness: 1,
            },
        ],
    )],
    activated: &[ActivatedAbility::saddle::<2>()],
    ..CardRules::EMPTY
};
