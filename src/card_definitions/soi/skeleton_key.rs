pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::SKULK)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedDealtCombatDamageToPlayer,
        &[
            Instruction::may_if(OptionalCondition::CanDraw, 2),
            Instruction::draw(1),
            Instruction::discard(1),
        ],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
