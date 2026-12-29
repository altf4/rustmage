pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DamageWithController {
            damage: 4,
            controller_damage: AmountValue::Stat(StatValue::PartySize),
        }],
    ),
    ..CardRules::EMPTY
};
