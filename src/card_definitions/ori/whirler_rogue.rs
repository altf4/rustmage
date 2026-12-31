pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5266),
        2,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(2),
                filter: SacrificeFilter::ARTIFACT,
            }),
            ..ActivationCost::ZERO
        },
        one(TargetRule::CREATURE),
        &[Instruction::cannot_be_blocked(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
