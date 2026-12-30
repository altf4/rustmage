pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::may(1),
            Instruction::mill(PlayerSet::Controller, 1),
        ],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::CONTROLLER_GRAVEYARD_CARD_TYPES, 4),
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
                .with_self_sacrifice(),
            TargetPlan::Groups(&[
                TargetSpec::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
                TargetSpec::up_to(1, TargetRule::in_your_graveyard(LAND_KIND)),
            ]),
            &[Instruction::all_targets(TargetMove::Hand)],
        )
    }],
    ..CardRules::EMPTY
};
