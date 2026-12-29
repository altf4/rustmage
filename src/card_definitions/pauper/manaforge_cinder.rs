pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(1)),
        &[Instruction::AddMana(ManaProduction::Choice {
            mask: colors::BLACK | colors::RED,
            amount: 1,
        })],
    )],
    extras: &CardExtras {
        activation_turn_limits: &[(0, 3)],
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
