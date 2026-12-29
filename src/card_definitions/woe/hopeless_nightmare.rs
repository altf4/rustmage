// Direct typed behavior from the pinned supplemental Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::discard_from(PlayerSet::Opponent, AmountValue::Fixed(1)),
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
        ]),
        TriggeredAbility::dies(&[Instruction::scry(2)]),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        &[Instruction::SacrificeSource],
    )],
    ..CardRules::EMPTY
};
