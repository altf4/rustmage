pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
        &[
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 2),
            Instruction::exile_and_play_through_next_turn(1),
        ],
    )],
    extras: &CardExtras {
        power_up_abilities: &[0],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
