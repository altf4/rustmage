const BONUS: Stats = Stats {
    power: 2,
    toughness: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedDealtCombatDamageToCreature,
        &[Instruction::create_tokens(Card(5246), 1)],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
