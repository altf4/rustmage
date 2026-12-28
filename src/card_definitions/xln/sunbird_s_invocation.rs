pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::RevealLibraryTopMayCastFreeUpTo(AmountValue::CastSpellManaValue),
            Instruction::BottomLookedLibraryRandom,
        ],
    }],
    ..CardRules::EMPTY
};
