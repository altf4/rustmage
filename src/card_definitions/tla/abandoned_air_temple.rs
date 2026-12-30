pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_WHITE,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::White])),
            &[Instruction::put_group_counters(
                BattlefieldGroup::YOUR_CREATURES,
                CounterKind::PlusOne,
                1,
            )],
        ),
    ],
    entry: EntryTapped::UnlessBasic,
    ..CardRules::EMPTY
};
