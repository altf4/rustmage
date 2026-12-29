pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::Damage(AmountValue::Sum(&[
            AmountValue::Fixed(3),
            AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
        ]))],
    ),
    ..CardRules::EMPTY
};
