pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSpellDealsDamage,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Flame,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Flame), 1)),
            ..ActivationCost::mana(generic(1))
        },
        &[Instruction::exile_and_play_this_turn(1)],
    )],
    ..CardRules::EMPTY
};
