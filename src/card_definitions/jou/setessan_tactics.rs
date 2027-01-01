pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::GrantTargetActivationUntilEndOfTurn(0),
        ],
    ),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::OTHER_CREATURE),
        &[Instruction::FightSource],
    )],
    extras: &CardExtras {
        self_granted_activation_templates: &[0],
        additional_target_mana: Some(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
