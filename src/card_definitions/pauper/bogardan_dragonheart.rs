pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::ZERO
        },
        &[Instruction::ChangeForm {
            subject: Subject::Source,
            mode: AnimationTypeMode::PreserveCardTypes,
            spec: &AnimationSpec {
                creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
                base: Some((4, 4)),
                keywords: Keywords::FLYING.union(Keywords::HASTE),
                ..AnimationSpec::UNTIL_END_OF_TURN
            },
            colors: None,
            base_size: None,
        }],
    )],
    ..CardRules::EMPTY
};
