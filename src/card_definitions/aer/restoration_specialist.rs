pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(ARTIFACT_KIND)),
            TargetSpec::up_to(1, TargetRule::in_your_graveyard(ENCHANTMENT_KIND)),
        ]),
        &[Instruction::all_targets(TargetMove::Hand)],
    )],
    ..CardRules::EMPTY
};
