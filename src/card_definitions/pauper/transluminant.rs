pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::White]))
        },
        &[Instruction::ScheduleStep {
            step: TriggerStep::End,
            relation: CastRelation::Any,
            ability: 0,
        }],
    )],
    ..CardRules::EMPTY
};
