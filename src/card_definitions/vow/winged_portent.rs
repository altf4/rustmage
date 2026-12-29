pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::ControlledCreatureKeywordCount(Keywords::FLYING)),
        )],
    ),
    extras: &CardExtras {
        cleave: Some(&CleaveSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::Blue, ChoiceColor::Green]),
            x_symbols: 0,
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            )],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
