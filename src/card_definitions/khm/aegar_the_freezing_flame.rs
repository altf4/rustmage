pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ExcessDamageToCreatureOrPlaneswalker {
            relation: CastRelation::Opponent,
            noncombat_only: false,
            damage_history: &[
                DamageHistorySource::Giant,
                DamageHistorySource::Wizard,
                DamageHistorySource::Spell,
            ],
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
