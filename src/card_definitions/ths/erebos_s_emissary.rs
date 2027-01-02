pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Discard,
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::ZERO
        },
        &[
            // Detachment in response can change who gets the bonus.
            Instruction::IfSourceSubtype {
                subtype: "Aura",
                skip: 2,
            },
            Instruction::grow(Subject::Attached, 2, 2),
            Instruction::Skip(1),
            Instruction::grow(Subject::Source, 2, 2),
        ],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
    }],
    extras: &CardExtras {
        bestow: Some((
            Card::from_catalogue_id(19751),
            ManaCost::with_symbols(5, &[ChoiceColor::Black]),
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
