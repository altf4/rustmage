pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 4),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
                ..ActivationCost::mana(ManaCost::BLACK)
            },
            &[Instruction::Regenerate(Subject::Source)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(2),
                    filter: SacrificeFilter::OTHER_CREATURE,
                }),
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
            },
            one(TargetRule::CREATURE),
            &[Instruction::DESTROY],
        ),
    ],
    ..CardRules::EMPTY
};
