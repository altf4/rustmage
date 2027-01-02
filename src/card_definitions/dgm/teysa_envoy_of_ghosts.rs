pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ProtectionFrom(
            ProtectionQuality::Creatures,
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::CreatureToController,
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[
            Instruction::destroy_permanent(Subject::Event),
            Instruction::create_tokens(Card(5477), 1),
        ],
    )],
    ..CardRules::EMPTY
};
