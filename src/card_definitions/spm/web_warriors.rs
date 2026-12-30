pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::put_group_counters(
            BattlefieldGroup::YOUR_OTHER_CREATURES,
            CounterKind::PlusOne,
            1,
        ),
    ])],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(4, &[ChoiceColor::White])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
