pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(1)),
                &[Instruction::AddMana(ManaProduction::Choice {
                    mask: colors::WHITE | colors::BLACK | colors::GREEN,
                    amount: 1,
                })],
            )
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
                &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
            )
        },
    ],
    ..CardRules::EMPTY
};
