pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::PLAYER),
            &[Instruction::SacrificeDiscardOrLoseLife {
                player: PlayerSet::Targeted,
                repetitions: AmountValue::Fixed(1),
                life: 3,
                exclude_target: false,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
            &[Instruction::Untap(Subject::Source)],
        ),
    ],
    ..CardRules::EMPTY
};
