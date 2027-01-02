pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Multiple {
                value: &AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                factor: 2,
            },
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(19962)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
