pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND | PLANESWALKER_KIND),
            predicate: &TargetPredicate::NotPutInGraveyardThisCombat,
        }),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
