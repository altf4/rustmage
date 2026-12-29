// Oracle and pinned XMage reviewed. The hand choice is limited to this exact four-card mill.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
            },
            &[
                Instruction::mill(PlayerSet::Controller, 4),
                Instruction::may_recover_milled(MilledFilter::Permanent),
                Instruction::create_tapped_tokens(Card(6009), 1),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
