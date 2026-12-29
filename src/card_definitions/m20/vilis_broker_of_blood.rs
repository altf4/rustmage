pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeLost {
            relation: CastRelation::You,
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::LifeEventAmount,
        )],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            life: 2,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -1, -1)],
    )],
    ..CardRules::EMPTY
};
