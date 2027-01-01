const CARD: TargetRule = TargetRule::in_your_graveyard(ENCHANTMENT_KIND);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Return target enchantment card from your graveyard to your hand.",
            targets: one(CARD),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Choose both modes.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(CARD),
                TargetSpec::one(TargetRule::ENCHANTMENT),
            ]),
            program: &[
                Instruction::RETURN_TO_HAND,
                Instruction::SelectGroup(1),
                Instruction::DESTROY,
            ],
        },
    ]),
    mode_counts: Some(&[1, 1, 2]),
    ..CardRules::EMPTY
};
