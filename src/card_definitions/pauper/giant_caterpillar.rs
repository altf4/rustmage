pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::create_tokens(
            Card::from_catalogue_id(16005),
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green]))
        },
        &[Instruction::ScheduleStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            ability: 0,
        }],
    )],
    ..CardRules::EMPTY
};
