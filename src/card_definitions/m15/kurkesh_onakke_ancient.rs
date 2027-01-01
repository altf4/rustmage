pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::NonmanaBattlefieldAbilityActivatedBy {
            relation: CastRelation::You,
            kinds: ARTIFACT_KIND,
        },
        &[
            Instruction::may_pay(&[ResolutionCost::mana(ManaCost::RED)], 1),
            Instruction::CopyCapturedActivatedAbility,
        ],
    )],
    ..CardRules::EMPTY
};
