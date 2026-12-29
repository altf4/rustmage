const BLADE_BONUS: Stats = Stats {
    power: 3,
    toughness: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        &[
            Instruction::draw(1),
            Instruction::CastHandFreeUpTo(AmountValue::DamageEventAmount),
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BLADE_BONUS)],
    }],
    ..CardRules::EMPTY
};
