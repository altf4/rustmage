pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::MayPayMana {
            cost: ManaCost::with_symbols(0, &[ChoiceColor::Red]),
            skip: 1,
        },
        Instruction::draw(1),
    ])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::TAP
        },
        one(TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
