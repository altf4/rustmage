pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(1),
                filter: SacrificeFilter::OTHER_CREATURE,
            }),
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::grow(Subject::Source, 2, 2),
            Instruction::IfSacrificedCreatureSubtype {
                subtype: "Saproling",
                skip: 1,
            },
            Instruction::gain_life(2),
        ],
    )],
    ..CardRules::EMPTY
};
