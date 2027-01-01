pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Black; 2]))
            .with_self_sacrifice(),
        one(TargetRule::PLAYER),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::SourcePower,
        )],
    )],
    ..CardRules::EMPTY
};
