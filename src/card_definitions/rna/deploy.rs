pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5266), 2),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
            ),
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11179)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
