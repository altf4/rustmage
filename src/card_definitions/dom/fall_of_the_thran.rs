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
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::NONE,
            program: &[Instruction::DestroyKindsRememberControllers(LAND_KIND)],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: RETURN_LANDS,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: RETURN_LANDS,
        },
    ],
    ..CardRules::EMPTY
};
