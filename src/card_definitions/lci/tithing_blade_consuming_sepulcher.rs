const CREATURE: SacrificeFilter = SacrificeFilter::CREATURE;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::sacrifice(
        PlayerSet::Opponent,
        CREATURE,
        1,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ExileControlledOrGraveyard,
                    filter: SacrificeFilter {
                        other: true,
                        ..CREATURE
                    },
                }),
                exile_self: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Black]))
            },
            &[Instruction::ReturnCraftedSourceTransformed],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
