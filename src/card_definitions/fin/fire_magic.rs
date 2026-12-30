pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Fire — {0} — Fire Magic deals 1 damage to each creature.",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES,
                AmountValue::Fixed(1),
            )],
        ),
        SpellMode::untargeted(
            "Fira — {2} — Fire Magic deals 2 damage to each creature.",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES,
                AmountValue::Fixed(2),
            )],
        ),
        SpellMode::untargeted(
            "Firaga — {5} — Fire Magic deals 3 damage to each creature.",
            &[Instruction::damage_group(
                BattlefieldGroup::CREATURES,
                AmountValue::Fixed(3),
            )],
        ),
    ]),
    mode_costs: Some(&[ManaCost::ZERO, generic(2), generic(5)]),
    ..CardRules::EMPTY
};
