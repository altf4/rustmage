pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(4, 0)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AttachedCreatureDealtNoCombatDamageToCreatureThisTurn,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        &[Instruction::SacrificeAttachedCreature],
    )],
    ..CardRules::EMPTY
};
