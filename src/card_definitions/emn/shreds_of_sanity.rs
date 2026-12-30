pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(INSTANT_KIND)),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(SORCERY_KIND)),
        ]),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::SelectGroup(1),
            Instruction::RETURN_TO_HAND,
            Instruction::discard(1),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
