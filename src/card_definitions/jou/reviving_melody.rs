const CREATURE: TargetRule = TargetRule::in_your_graveyard(CREATURE_KIND);
const ENCHANTMENT: TargetRule = TargetRule::in_your_graveyard(ENCHANTMENT_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target creature card from your graveyard to your hand.",
            targets: one(CREATURE),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Return target enchantment card from your graveyard to your hand.",
            targets: one(ENCHANTMENT),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Choose both",
            targets: TargetPlan::Groups(&[TargetSpec::one(CREATURE), TargetSpec::one(ENCHANTMENT)]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::RETURN_TO_HAND,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
