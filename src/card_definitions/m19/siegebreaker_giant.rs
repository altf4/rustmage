// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 3),
    keywords: Keywords::TRAMPLE,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        one(TargetRule::CREATURE),
        &[Instruction::prevent_blocking(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
