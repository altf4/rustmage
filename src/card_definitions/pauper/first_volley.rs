pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DamageWithController {
            damage: 1,
            controller_damage: AmountValue::Fixed(1),
        }],
    ),
    ..CardRules::EMPTY
};
