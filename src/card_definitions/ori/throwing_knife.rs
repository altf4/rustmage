pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(Stats {
            power: 2,
            toughness: 0,
        })],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EquippedAttacks,
        targets: one(TargetRule::Any),
        program: &[
            Instruction::may_sacrifice(SacrificeFilter::SOURCE, 1),
            Instruction::damage(2),
        ],
    }],
    ..CardRules::EMPTY
};
