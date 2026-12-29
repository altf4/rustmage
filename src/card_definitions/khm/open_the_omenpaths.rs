pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Two mana of each color selected",
            &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::DistinctColorPair { amount: 2 },
                quality: &ManaQuality::restricted(ManaRestriction::SpellKinds(
                    CREATURE_KIND | ENCHANTMENT_KIND,
                )),
            })],
        ),
        SpellMode::untargeted(
            "Increase attacking power",
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                0,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
