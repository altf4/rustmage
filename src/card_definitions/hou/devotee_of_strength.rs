// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 2, 2)],
    )],
    ..CardRules::EMPTY
};
