pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::surveil(1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyard,
                filter: SacrificeFilter::ANY,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::colorless(1),
            quality: &ManaQuality::restricted(ManaRestriction::ColoredSpellWithoutX),
        })],
    )],
    ..CardRules::EMPTY
};
