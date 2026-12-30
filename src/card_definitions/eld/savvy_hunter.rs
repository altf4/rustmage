pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksOrBlocks,
        &[Instruction::create_tokens(Card::from_catalogue_id(5246), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(2),
                filter: SacrificeFilter::FOOD,
            }),
            ..ActivationCost::ZERO
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
