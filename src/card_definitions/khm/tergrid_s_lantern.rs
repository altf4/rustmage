pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::PLAYER),
            &[Instruction::TargetSacrificeDiscardOrLoseLife(3)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
            &[Instruction::Untap(Subject::Source)],
        ),
    ],
    ..CardRules::EMPTY
};
