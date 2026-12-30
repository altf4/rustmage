pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::ward::<2>(),
        TriggeredAbility::attacks(&[Instruction::PutPowerExcessCounters {
            filter: CreatureFilter::YOURS,
        }]),
    ],
    ..CardRules::EMPTY
};
