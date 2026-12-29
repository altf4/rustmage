pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::RED)
        },
        one(TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
