pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE
        .union(Keywords::DEATHTOUCH)
        .union(Keywords::HASTE)
        .union(Keywords::NO_POWER_LE_TWO_BLOCKERS),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ControlledCreatureCombatDamageCantBePrevented],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Source,
            combat_only: true,
            opponent_only: true,
            one_or_more: false,
        },
        targets: one(TargetRule::permanent(
            PLANESWALKER_KIND,
            TargetRelation::DamagedPlayer,
        )),
        program: &[Instruction::damage_amount(AmountValue::DamageEventAmount)],
    }],
    ..CardRules::EMPTY
};
