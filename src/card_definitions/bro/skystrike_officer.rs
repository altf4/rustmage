pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::create_tokens(
        Card(6973),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapPermanents(3),
                filter: SacrificeFilter {
                    subtype: Some("Soldier"),
                    ..SacrificeFilter::ANY
                },
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
