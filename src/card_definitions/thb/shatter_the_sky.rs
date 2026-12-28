pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(
                PlayerSet::ControllingCreaturePowerAtLeast(4),
                AmountValue::Fixed(1),
            ),
            Instruction::DestroyCreaturesWithoutKinds(0),
        ],
    ),
    ..CardRules::EMPTY
};
