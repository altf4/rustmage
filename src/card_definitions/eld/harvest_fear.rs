pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::discard_from(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(10461)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
