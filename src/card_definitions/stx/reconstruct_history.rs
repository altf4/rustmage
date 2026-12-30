pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(INSTANT_KIND)),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(SORCERY_KIND)),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(PLANESWALKER_KIND)),
        ]),
        &[
            Instruction::all_targets(TargetMove::Hand),
            Instruction::ExileResolvingSpell,
        ],
    ),
    ..CardRules::EMPTY
};
