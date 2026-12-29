const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::YOUR_CREATURE)),
    aura: Some(AuraSpec::YOUR_CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        program: &[Instruction::damage(4)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    ..CardRules::EMPTY
};
