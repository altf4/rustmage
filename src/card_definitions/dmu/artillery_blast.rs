pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::Damage(AmountValue::Sum(&[
            AmountValue::Fixed(1),
            AmountValue::Stat(StatValue::ControllerDomain),
        ]))],
    ),
    ..CardRules::EMPTY
};
