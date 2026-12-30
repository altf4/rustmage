pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Spirit"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        &[Instruction::AddMana(ManaProduction::colored(
            ChoiceColor::Red,
            1,
        ))],
    )],
    ..CardRules::EMPTY
};
