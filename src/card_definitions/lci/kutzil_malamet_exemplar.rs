pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::Creatures {
                filter: CreatureFilter::YOURS,
                qualification: DamageQualification::PowerAboveBase,
            },
            combat_only: true,
            opponent_only: false,
            one_or_more: true,
        },
        &[Instruction::draw(1)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StaticCastRestriction(1)],
    }],
    ..CardRules::EMPTY
};
