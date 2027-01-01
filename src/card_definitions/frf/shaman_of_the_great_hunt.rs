pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::put_counters(
            Subject::DamageDealer,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            alternatives: &[
                ManaCost::with_symbols(2, &[ChoiceColor::Green, ChoiceColor::Blue]),
                ManaCost::with_symbols(2, &[ChoiceColor::Blue; 2]),
            ],
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green; 2]))
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                minimum: 4,
                other: false,
            }),
        )],
    )],
    ..CardRules::EMPTY
};
