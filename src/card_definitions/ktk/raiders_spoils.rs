pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::YOURS],
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::PlayerDamaged {
            subject: DamageSubject::ControlledSubtypes(&["Warrior"]),
            combat_only: true,
            opponent_only: false,
            one_or_more: false,
        },
        &[Instruction::may_pay_life(1, 1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
