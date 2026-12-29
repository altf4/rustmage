pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Two mana of each color selected",
            targets: TargetPlan::NONE,
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::DistinctColorPair { amount: 2 },
                quality: &ManaQuality {
                    restriction: ManaRestriction::SpellKinds(1 | 32),
                    retention: ManaRetention::Step,
                    spell_bonus: ManaSpellBonus::None,
                },
            })],
        },
        SpellMode {
            text: "Increase attacking power",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                1,
                0,
            )],
        },
    ]),
    ..CardRules::EMPTY
};
