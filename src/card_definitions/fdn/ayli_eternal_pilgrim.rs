// Directly authored from complete Oracle and pinned XMage implementations.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEATHTOUCH,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::mana(generic(1))
            },
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::SacrificedToughness,
            )],
        ),
        ActivatedAbility {
            guard: ActivationGuard::at_least(
                StatValue::ControllerLifeAboveStarting { minimum: 10 },
                1,
            ),
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        1,
                        &[ChoiceColor::White, ChoiceColor::Black],
                    ))
                },
                one(TargetRule::NONLAND_PERMANENT),
                &[Instruction::EXILE],
            )
        },
    ],
    ..CardRules::EMPTY
};
