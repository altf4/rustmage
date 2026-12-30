pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Coordinated Maneuver deals damage equal to the number of creatures you control to target creature or planeswalker.",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage_amount(AmountValue::Stat(
                StatValue::Count(CountFilter::controlled(CREATURE_KIND)),
            ))],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
