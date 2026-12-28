pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::BoostControlledPermanentsAndGrantTrigger {
            filter: ControlledPermanentFilter {
                all_kinds: 1,
                ..ControlledPermanentFilter::ANY
            },
            stats: Stats {
                power: 2,
                toughness: 2,
            },
            keywords: Keywords::NONE,
            trigger: 0,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(
            &TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
        ),
        targets: one(TargetRule::DefendingPermanent(16 | 32)),
        program: &[Instruction::Destroy],
    }],
    ..CardRules::EMPTY
};
