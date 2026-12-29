pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NonmanaBattlefieldAbilityActivatedBy {
            relation: CastRelation::You,
            kinds: CREATURE_KIND | ARTIFACT_KIND,
        },
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::Fixed(1),
            power: 1,
            toughness: 1,
        }],
    )],
    ..CardRules::EMPTY
};
