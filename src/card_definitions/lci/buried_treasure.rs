pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::any_color(1))],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    exile_self: true,
                    ..ActivationCost::mana(generic(5))
                },
                &[Instruction::Discover(AmountValue::Fixed(5))],
            )
        },
    ],
    ..CardRules::EMPTY
};
