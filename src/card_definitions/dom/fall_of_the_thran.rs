const RETURN_LANDS: &[Instruction] = &[Instruction::ChooseObjects {
    kind: EffectChoiceKind::ReturnOwnGraveyardLands,
    players: PlayerSet::Each,
    filter: SacrificeFilter::LAND,
    amount: AmountValue::Fixed(2),
    optional_skip: None,
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::DestroyKindsRememberControllers(LAND_KIND)],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, RETURN_LANDS),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 3 }, RETURN_LANDS),
    ],
    ..CardRules::EMPTY
};
