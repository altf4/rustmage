pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::damage_amount(AmountValue::Sum(&[
            AmountValue::Fixed(1),
            AmountValue::Stat(StatValue::ControllerDomain),
        ]))],
    ),
    ..CardRules::EMPTY
};
