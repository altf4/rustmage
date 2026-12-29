const COLORLESS: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        COLORLESS,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileGraveyardCards(1),
                    filter: SacrificeFilter::LAND,
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AnimateSource(AnimationSpec {
                artifact: false,
                creature_types: AnimationCreatureTypes::Named(&["Elemental"]),
                base: Some((3, 4)),
                keywords: Keywords::NONE,
                duration: AnimationDuration::EndOfTurn,
            })],
            ..COLORLESS
        },
    ],
    ..CardRules::EMPTY
};
