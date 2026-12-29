// Direct typed behavior from complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::NoMaximumHandSize],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledNoncombatSources,
            combat_only: false,
            opponent_only: true,
            one_or_more: false,
        },
        &[Instruction::Draw(
            PlayerSet::Controller,
            AmountValue::DamageEventAmount,
        )],
    )],
    ..CardRules::EMPTY
};
