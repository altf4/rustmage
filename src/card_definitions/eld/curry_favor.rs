const KNIGHTS: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Knight"),
    ..CountFilter::controlled(0)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLife(PlayerSet::Controller, KNIGHTS),
            Instruction::LoseLife(PlayerSet::Opponent, KNIGHTS),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10465)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
