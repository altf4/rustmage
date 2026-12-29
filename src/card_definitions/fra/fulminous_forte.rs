pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Fulminous Forte deals 1 damage to each creature and planeswalker your opponents control.",
            &[Instruction::damage_group(
                BattlefieldGroup::OPPOSING_CREATURES_OR_PLANESWALKERS,
                AmountValue::Fixed(1),
            )],
        ),
        SpellMode {
            text: "Fulminous Forte deals 5 damage to target creature or planeswalker.",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage(5)],
        },
    ]),
    ..CardRules::EMPTY
};
