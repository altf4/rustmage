// Direct typed Oracle behavior; source and dependencies pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::ward_costs(&[ResolutionCost::life(
            AmountValue::Fixed(2),
        )])],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::in_your_graveyard(CREATURE_KIND),
            predicate: &TargetPredicate::Subtype("Zombie"),
        }),
        &[Instruction::GrantGraveyardCast(GraveyardCastKind::Cast)],
    )],
    ..CardRules::EMPTY
};
