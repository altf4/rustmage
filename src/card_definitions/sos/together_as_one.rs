// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            }),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::ColorsSpent),
            Instruction::SelectGroup(1),
            Instruction::Damage(AmountValue::ColorsSpent),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::ColorsSpent),
        ],
    ),
    ..CardRules::EMPTY
};
