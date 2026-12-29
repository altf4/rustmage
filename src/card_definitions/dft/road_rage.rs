// Full pinned Oracle and XMage: count the controlled Mount/Vehicle union once.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::Damage(AmountValue::Sum(&[
            AmountValue::Fixed(2),
            AmountValue::Stat(StatValue::CountUnion(&[
                CountFilter {
                    subtype: Some("Mount"),
                    ..CountFilter::controlled(0)
                },
                CountFilter {
                    subtype: Some("Vehicle"),
                    ..CountFilter::controlled(0)
                },
            ])),
        ]))],
    ),
    ..CardRules::EMPTY
};
