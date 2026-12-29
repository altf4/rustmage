pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::mill(PlayerSet::Controller, 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardCards(1),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana_and_tap(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
