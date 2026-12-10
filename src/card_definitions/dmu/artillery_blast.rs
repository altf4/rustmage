pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: -1,
            other: false,
            nonland: false,
            tapped: true,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::DamageScaled(AmountValue::Sum(&[
            AmountValue::Fixed(1),
            AmountValue::Stat(StatValue::ControllerDomain),
        ]))],
    ),
    ..CardRules::EMPTY
};
