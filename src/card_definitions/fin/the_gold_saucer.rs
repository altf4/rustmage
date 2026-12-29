// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::IfCoinFlipWon { skip: 1 },
                Instruction::create_tokens(Card(5302), 1),
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::SacrificePermanents(2),
                    filter: SacrificeFilter::ARTIFACT,
                }),
                tap: true,
                ..ActivationCost::mana(generic(3))
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
