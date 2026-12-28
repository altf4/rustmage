pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageWithController {
            damage: 4,
            controller_damage: AmountValue::Fixed(2),
        }],
    ),
    ..CardRules::EMPTY
};
