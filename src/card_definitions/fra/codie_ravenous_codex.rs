// Direct Oracle and pinned XMage rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::PreparedSpell,
            ordinal: None,
        },
        &[Instruction::CopyPreparedCastSpell],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &ChoiceColor::ALL))
        },
        &[Instruction::PrepareControlledCreatures],
    )],
    ..CardRules::EMPTY
};
