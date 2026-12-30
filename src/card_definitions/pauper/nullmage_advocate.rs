pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        TargetPlan::Groups(&[
            TargetSpec::exactly(2, TargetRule::graveyard(0, TargetRelation::Opponent)),
            TargetSpec::one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
        ],
    )],
    ..CardRules::EMPTY
};
