// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        one(TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
