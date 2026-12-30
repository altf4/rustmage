pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Madness,
            &[Instruction::OfferMadnessCast(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Red],
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
